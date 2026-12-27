//! Multiline chat composer backed by `srx_editor::RopeBuffer` (`design/workbench.md`).
//!
//! Keeps IME preedit ephemeral, enforces [`COMPOSER_MAX_BUF_BYTES`] (`256 KiB`), collapses
//! large pastes into attachment chips, and re-scans submitted payloads via [`DropPasteGuard`].

pub use crate::gpui::input::COMPOSER_MAX_BUF_BYTES;
use crate::security::DropPasteGuard;
use gpui::{
    Bounds, Context, IntoElement, ParentElement, Pixels, Render, SharedString, Styled, Window,
    canvas, div, px,
};
use srx_editor::{CursorSelection, ImePreedit, RopeBuffer, TextBuffer, TextEdit};
use srx_kit::SurfaceError;
use srx_proto::{ByteOffset, CHAT_INLINE_PROMPT_MAX_BYTES, CharOffset, EgressTier};
use std::cell::Cell;
use std::rc::Rc;

/// Attachment chip storing a sanitized paste larger than [`crate::security::LARGE_PASTE_CHIP_BYTES`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LargePasteChip {
    pub id: u64,
    pub byte_len: usize,
    pub preview: String,
    pub payload: String,
}

/// Active completion trigger detected immediately before the caret.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompletionTrigger {
    AtFile { query: String },
    SlashCommand { query: String },
}

/// Three-group backend picker taxonomy rendered above or beside the composer footer.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum BackendPickerGroup {
    #[default]
    Local,
    CloudApi,
    ExternalAcp,
}

impl BackendPickerGroup {
    /// Returns the short UI label for this backend picker group.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Local => "Local",
            Self::CloudApi => "Cloud API",
            Self::ExternalAcp => "External ACP",
        }
    }
}

/// Validated submission payload ready for off-thread dispatch (`chat_stream.rs`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComposerSubmission {
    pub text: String,
    pub requires_cas_handle: bool,
    pub chips: Vec<LargePasteChip>,
}

/// Headless multiline composer model backed by [`srx_editor::RopeBuffer`].
#[derive(Debug, Clone)]
pub struct ComposerModel {
    buffer: RopeBuffer,
    selection: CursorSelection,
    preedit: Option<ImePreedit>,
    ime_active: bool,
    send_on_enter: bool,
    is_streaming: bool,
    chips: Vec<LargePasteChip>,
    next_chip_id: u64,
    max_bytes: usize,
}

impl Default for ComposerModel {
    fn default() -> Self {
        Self::new()
    }
}

impl ComposerModel {
    /// Creates an empty composer capped at [`COMPOSER_MAX_BUF_BYTES`].
    #[must_use]
    pub fn new() -> Self {
        Self {
            buffer: RopeBuffer::new(),
            selection: CursorSelection::caret(CharOffset(0)),
            preedit: None,
            ime_active: false,
            send_on_enter: true,
            is_streaming: false,
            chips: Vec::new(),
            next_chip_id: 1,
            max_bytes: COMPOSER_MAX_BUF_BYTES,
        }
    }

    /// Returns the full committed text inside the underlying [`RopeBuffer`].
    #[must_use]
    pub fn text(&self) -> String {
        let len = self.buffer.len_bytes();
        self.buffer
            .slice_utf8(ByteOffset(0)..len)
            .unwrap_or_default()
    }

    /// Returns the committed UTF-8 byte length.
    #[must_use]
    pub fn len_bytes(&self) -> usize {
        self.buffer.len_bytes().0 as usize
    }

    /// Returns `true` when both the inline buffer and attachment chips are empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len_bytes() == 0 && self.chips.is_empty()
    }

    /// Returns the active caret/selection in scalar character coordinates.
    #[must_use]
    pub const fn selection(&self) -> CursorSelection {
        self.selection
    }

    /// Returns any ephemeral IME preedit text.
    #[must_use]
    pub fn preedit(&self) -> Option<&ImePreedit> {
        self.preedit.as_ref()
    }

    /// Updates ephemeral IME preedit without mutating committed `BufferRev`.
    pub fn set_preedit(&mut self, preedit: Option<ImePreedit>) {
        self.ime_active = preedit.is_some();
        self.buffer.set_preedit(preedit.clone());
        self.preedit = preedit;
    }

    /// Sets explicit IME composition state for Enter-key arbitration.
    pub fn set_ime_active(&mut self, active: bool) {
        self.ime_active = active;
    }

    /// Returns whether Enter submits directly instead of inserting a newline.
    #[must_use]
    pub const fn send_on_enter(&self) -> bool {
        self.send_on_enter
    }

    /// Configures whether Enter submits directly.
    pub fn set_send_on_enter(&mut self, send_on_enter: bool) {
        self.send_on_enter = send_on_enter;
    }

    /// Returns whether an assistant turn is currently streaming.
    #[must_use]
    pub const fn is_streaming(&self) -> bool {
        self.is_streaming
    }

    /// Toggles streaming state (switches primary CTA between Send and Stop).
    pub fn set_streaming(&mut self, streaming: bool) {
        self.is_streaming = streaming;
    }

    /// Returns all attached large-paste chips.
    #[must_use]
    pub fn chips(&self) -> &[LargePasteChip] {
        &self.chips
    }

    /// Removes a large-paste chip by `id`.
    pub fn remove_chip(&mut self, id: u64) -> bool {
        let before = self.chips.len();
        self.chips.retain(|c| c.id != id);
        self.chips.len() != before
    }

    /// Inserts sanitized plain text at the current selection.
    ///
    /// Returns `Ok(true)` when the input exceeded [`crate::security::LARGE_PASTE_CHIP_BYTES`] and collapsed into
    /// a [`LargePasteChip`], or `Ok(false)` when inserted inline.
    pub fn insert_text(&mut self, raw: &str) -> Result<bool, SurfaceError> {
        let clean = DropPasteGuard::new().sanitize_plain_text(raw)?;
        if clean.collapsed_to_chip {
            let total_after = self.composed_byte_len().saturating_add(clean.text.len());
            if total_after > self.max_bytes {
                return Err(SurfaceError::Platform(
                    "composer payload exceeds 256 KiB cap".to_owned(),
                ));
            }
            let preview: String = clean
                .text
                .lines()
                .next()
                .unwrap_or("")
                .chars()
                .take(48)
                .collect();
            let id = self.next_chip_id;
            self.next_chip_id = self.next_chip_id.saturating_add(1);
            self.chips.push(LargePasteChip {
                id,
                byte_len: clean.text.len(),
                preview,
                payload: clean.text,
            });
            return Ok(true);
        }

        let (start_ch, end_ch) = self.selection.ordered();
        let start_byte = self
            .buffer
            .char_to_byte(start_ch)
            .map_err(|e| SurfaceError::Platform(e.to_string()))?;
        let end_byte = self
            .buffer
            .char_to_byte(end_ch)
            .map_err(|e| SurfaceError::Platform(e.to_string()))?;
        let removed_bytes = end_byte.0.saturating_sub(start_byte.0) as usize;
        let next_bytes = self
            .composed_byte_len()
            .saturating_sub(removed_bytes)
            .saturating_add(clean.text.len());
        if next_bytes > self.max_bytes {
            return Err(SurfaceError::Platform(
                "composer buffer exceeds 256 KiB cap".to_owned(),
            ));
        }

        let expected = self.buffer.rev();
        let inserted_chars = clean.text.chars().count() as u64;
        self.buffer
            .apply_batch(
                expected,
                &[TextEdit {
                    range: start_byte..end_byte,
                    replacement: clean.text,
                }],
            )
            .map_err(|e| SurfaceError::Platform(e.to_string()))?;
        let next_caret = CharOffset(start_ch.0.saturating_add(inserted_chars));
        self.selection = CursorSelection::caret(next_caret);
        Ok(false)
    }

    /// Deletes the active selection or the single scalar character before the caret.
    pub fn backspace(&mut self) -> bool {
        let (start_ch, end_ch) = self.selection.ordered();
        let (del_start, del_end) = if start_ch.0 != end_ch.0 {
            (start_ch, end_ch)
        } else if start_ch.0 > 0 {
            (CharOffset(start_ch.0 - 1), start_ch)
        } else {
            return false;
        };
        let Ok(sb) = self.buffer.char_to_byte(del_start) else {
            return false;
        };
        let Ok(eb) = self.buffer.char_to_byte(del_end) else {
            return false;
        };
        let expected = self.buffer.rev();
        if self
            .buffer
            .apply_batch(
                expected,
                &[TextEdit {
                    range: sb..eb,
                    replacement: String::new(),
                }],
            )
            .is_err()
        {
            return false;
        }
        self.selection = CursorSelection::caret(del_start);
        true
    }

    /// Computes whether pressing Enter submits the prompt.
    ///
    /// Always returns `false` while an IME composition is active.
    #[must_use]
    pub const fn should_submit_on_enter(&self, shift_held: bool, cmd_or_ctrl_held: bool) -> bool {
        if self.ime_active || self.preedit.is_some() {
            return false;
        }
        if cmd_or_ctrl_held {
            return true;
        }
        if shift_held {
            return false;
        }
        self.send_on_enter
    }

    /// Detects an active `@file` or leading `/slash` completion trigger before the caret.
    #[must_use]
    pub fn completion_trigger(&self) -> Option<CompletionTrigger> {
        let text = self.text();
        let caret_byte = self
            .buffer
            .char_to_byte(self.selection.head)
            .map_or(text.len(), |b| (b.0 as usize).min(text.len()));
        let prefix = text.get(..caret_byte)?;
        if let Some(rest) = prefix.strip_prefix('/')
            && !rest.contains(char::is_whitespace)
        {
            return Some(CompletionTrigger::SlashCommand {
                query: rest.to_owned(),
            });
        }
        let token = prefix.rsplit(char::is_whitespace).next()?;
        if let Some(query) = token.strip_prefix('@') {
            return Some(CompletionTrigger::AtFile {
                query: query.to_owned(),
            });
        }
        None
    }

    /// Validates and prepares the final submission payload, re-scanning for secrets at submit time.
    pub fn prepare_submit(
        &self,
        egress: EgressTier,
        allow_secret_override: bool,
    ) -> Result<ComposerSubmission, SurfaceError> {
        let mut combined = self.text();
        for chip in &self.chips {
            if !combined.is_empty() {
                combined.push_str("\n\n");
            }
            combined.push_str(&chip.payload);
        }
        let validated =
            DropPasteGuard::new().validate_submit_text(&combined, egress, allow_secret_override)?;
        let requires_cas_handle = validated.len() > CHAT_INLINE_PROMPT_MAX_BYTES;
        Ok(ComposerSubmission {
            text: validated,
            requires_cas_handle,
            chips: self.chips.clone(),
        })
    }

    /// Clears inline buffer, selection, preedit, and attachment chips.
    pub fn clear(&mut self) {
        self.buffer = RopeBuffer::new();
        self.selection = CursorSelection::caret(CharOffset(0));
        self.preedit = None;
        self.ime_active = false;
        self.chips.clear();
    }

    fn composed_byte_len(&self) -> usize {
        let chips_len: usize = self.chips.iter().map(|c| c.payload.len()).sum();
        self.len_bytes().saturating_add(chips_len)
    }
}

/// GPUI entity presenting [`ComposerModel`] with a painted `Bounds<Pixels>` IME anchor cell.
pub struct ComposerView {
    pub model: ComposerModel,
    pub ime_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    pub backend_group: BackendPickerGroup,
    pub selected_backend_label: SharedString,
}

impl Default for ComposerView {
    fn default() -> Self {
        Self::new()
    }
}

impl ComposerView {
    /// Creates an empty composer view with a fresh IME anchor bounds cell.
    #[must_use]
    pub fn new() -> Self {
        Self {
            model: ComposerModel::new(),
            ime_bounds: Rc::new(Cell::new(None)),
            backend_group: BackendPickerGroup::Local,
            selected_backend_label: SharedString::from("Local"),
        }
    }
}

impl Render for ComposerView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<'_, Self>) -> impl IntoElement {
        let bounds_cell = Rc::clone(&self.ime_bounds);
        let display_text = match self.model.preedit() {
            Some(pre) if !pre.text.is_empty() => format!("{}{}", self.model.text(), pre.text),
            _ => self.model.text(),
        };
        let cta_label = if self.model.is_streaming() {
            "Stop"
        } else {
            "Send"
        };
        let chip_count = self.model.chips().len();
        let backend_label = format!(
            "{} / {}",
            self.backend_group.label(),
            self.selected_backend_label
        );

        div()
            .relative()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .p(px(10.0))
            .rounded(px(8.0))
            .child(
                canvas(
                    move |bounds, _window, _cx| {
                        bounds_cell.set(Some(bounds));
                    },
                    |_bounds, _state, _window, _cx| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .child(div().text_sm().child(SharedString::from(display_text)))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .text_xs()
                    .child(SharedString::from(if chip_count > 0 {
                        format!("{backend_label} ({chip_count} paste chip)")
                    } else {
                        backend_label
                    }))
                    .child(cta_label),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn composer_enforces_ime_enter_guard_triggers_chips_and_cas_threshold() {
        let mut model = ComposerModel::new();
        assert!(!model.insert_text("/plan").unwrap_or(true));
        assert_eq!(
            model.completion_trigger(),
            Some(CompletionTrigger::SlashCommand {
                query: "plan".to_owned()
            })
        );
        model.clear();

        assert!(!model.insert_text("look at @crates/srx").unwrap_or(true));
        assert_eq!(
            model.completion_trigger(),
            Some(CompletionTrigger::AtFile {
                query: "crates/srx".to_owned()
            })
        );

        // Enter never submits during active IME composition.
        assert!(model.should_submit_on_enter(false, false));
        assert!(!model.should_submit_on_enter(true, false));
        assert!(model.should_submit_on_enter(true, true));
        model.set_preedit(Some(ImePreedit {
            anchor: CharOffset(0),
            text: "にほん".to_owned(),
            cursor_range: None,
        }));
        assert!(!model.should_submit_on_enter(false, false));
        assert!(!model.should_submit_on_enter(false, true));
        model.set_preedit(None);
        assert!(model.should_submit_on_enter(false, false));

        // Large paste collapses into a chip and sets requires_cas_handle above 48 KiB.
        let large = "x".repeat(CHAT_INLINE_PROMPT_MAX_BYTES + 128);
        assert!(model.insert_text(&large).unwrap_or(false));
        assert_eq!(model.chips().len(), 1);
        let sub = model
            .prepare_submit(EgressTier::AirgapLocal, false)
            .unwrap_or_else(|e| panic!("submit failed: {e}"));
        assert!(sub.requires_cas_handle);

        // Preserves generics and refuses oversized buffer beyond 256 KiB.
        let mut small = ComposerModel::new();
        assert!(!small.insert_text("Result<Vec<T>, E>").unwrap_or(true));
        assert_eq!(small.text(), "Result<Vec<T>, E>");
        let too_big = "z".repeat(COMPOSER_MAX_BUF_BYTES + 1);
        assert!(small.insert_text(&too_big).is_err());

        // Submit-time re-scan blocks secrets immediately on insert.
        let mut with_secret = ComposerModel::new();
        assert_eq!(
            with_secret.insert_text("AKIAIOSFODNN7EXAMPLE"),
            Err(SurfaceError::SecretBlocked)
        );
    }

    #[test]
    fn backend_picker_groups_have_stable_labels() {
        assert_eq!(BackendPickerGroup::Local.label(), "Local");
        assert_eq!(BackendPickerGroup::CloudApi.label(), "Cloud API");
        assert_eq!(BackendPickerGroup::ExternalAcp.label(), "External ACP");
    }
}
