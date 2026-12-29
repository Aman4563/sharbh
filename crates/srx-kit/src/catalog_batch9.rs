//! Code-level Prangri M3B Batch 9 control models (`63`-widget catalog parity).
//!
//! Pure Rust, `#![forbid(unsafe_code)]`, `wasm32`-clean, and zero Cargo edge into `./prangri/`.

use crate::controls::sanitize_scrubbed_bounded;

/// Hard upper bound on UTF-8 bytes retained for avatar display names.
pub const MAX_AVATAR_NAME_BYTES: usize = 96;

/// Hard upper bound on UTF-8 bytes retained for avatar role or subtitle text.
pub const MAX_AVATAR_ROLE_BYTES: usize = 64;

/// Minimum number of PIN/OTP cells.
pub const MIN_PIN_CELLS: usize = 4;

/// Maximum number of PIN/OTP cells.
pub const MAX_PIN_CELLS: usize = 8;

/// Hard upper bound on UTF-8 bytes retained for PIN input labels.
pub const MAX_PIN_LABEL_BYTES: usize = 128;

/// Hard upper bound on placeholder rows drawn inside one [`SkeletonPlaceholderModel`].
pub const MAX_SKELETON_ROWS: usize = 12;

/// Hard upper bound on UTF-8 bytes retained for skeleton status labels.
pub const MAX_SKELETON_LABEL_BYTES: usize = 128;

const STAGGERED_BPS: [u16; 6] = [8_500, 6_800, 9_200, 5_500, 7_600, 6_200];

fn derive_initials(name: &str) -> String {
    let mut out = String::with_capacity(2);
    for word in name.split_whitespace() {
        if let Some(ch) = word.chars().find(char::is_ascii_alphanumeric) {
            out.push(ch.to_ascii_uppercase());
            if out.len() == 2 {
                break;
            }
        }
    }
    if out.is_empty() { "??".to_owned() } else { out }
}

/// Non-color user or agent presence indicator.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PresenceStatus {
    Online,
    Busy,
    Away,
    #[default]
    Offline,
}

impl PresenceStatus {
    /// Returns the non-color ASCII tag for this presence state.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Online => "[ON]",
            Self::Busy => "[BY]",
            Self::Away => "[AW]",
            Self::Offline => "[OF]",
        }
    }

    /// Returns the plain-text presence label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Online => "Online",
            Self::Busy => "Busy",
            Self::Away => "Away",
            Self::Offline => "Offline",
        }
    }
}

/// Compact initials avatar paired with display name and presence status (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AvatarBadgeModel {
    widget_id: u64,
    display_name: String,
    initials: String,
    subtitle: String,
    status: PresenceStatus,
    interactive: bool,
    disabled: bool,
    focused: bool,
}

impl AvatarBadgeModel {
    /// Creates an [`AvatarBadgeModel`] with auto-derived uppercase initials.
    #[must_use]
    pub fn new(widget_id: u64, display_name: impl Into<String>, status: PresenceStatus) -> Self {
        let name = sanitize_scrubbed_bounded(&display_name.into(), MAX_AVATAR_NAME_BYTES);
        let initials = derive_initials(&name);
        Self {
            widget_id,
            display_name: name,
            initials,
            subtitle: String::new(),
            status,
            interactive: false,
            disabled: false,
            focused: false,
        }
    }

    /// Overrides the auto-derived initials (sanitized and capped at 2 ASCII chars).
    #[must_use]
    pub fn with_initials(mut self, initials: impl Into<String>) -> Self {
        let cleaned = sanitize_scrubbed_bounded(&initials.into(), 8);
        let mut out = String::with_capacity(2);
        for ch in cleaned.chars().filter(char::is_ascii_alphanumeric) {
            out.push(ch.to_ascii_uppercase());
            if out.len() == 2 {
                break;
            }
        }
        self.initials = if out.is_empty() {
            derive_initials(&self.display_name)
        } else {
            out
        };
        self
    }

    /// Attaches a sanitized role or subtitle string.
    #[must_use]
    pub fn with_subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = sanitize_scrubbed_bounded(&subtitle.into(), MAX_AVATAR_ROLE_BYTES);
        self
    }

    /// Marks the badge interactive when `true`.
    #[must_use]
    pub const fn with_interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }

    /// Disables activation when `true`.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Updates keyboard focus state.
    pub const fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Updates presence status.
    pub const fn set_status(&mut self, status: PresenceStatus) {
        self.status = status;
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> u64 {
        self.widget_id
    }

    /// Borrows the sanitized display name.
    #[must_use]
    pub fn display_name(&self) -> &str {
        &self.display_name
    }

    /// Borrows the rendered initials.
    #[must_use]
    pub fn initials(&self) -> &str {
        &self.initials
    }

    /// Borrows the optional subtitle text.
    #[must_use]
    pub fn subtitle(&self) -> &str {
        &self.subtitle
    }

    /// Returns the active presence status.
    #[must_use]
    pub const fn status(&self) -> PresenceStatus {
        self.status
    }

    /// Reports whether the badge is interactive.
    #[must_use]
    pub const fn is_interactive(&self) -> bool {
        self.interactive
    }

    /// Reports whether the badge is disabled.
    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Reports whether the badge holds keyboard focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }
}

/// Fixed-length OTP/PIN entry model with masking (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PinCodeInputModel {
    widget_id: u64,
    label: String,
    cells: Vec<Option<char>>,
    cursor: usize,
    masked: bool,
    alphanumeric: bool,
    disabled: bool,
    invalid: bool,
    focused: bool,
}

impl PinCodeInputModel {
    /// Creates a [`PinCodeInputModel`] clamped to `MIN_PIN_CELLS..=MAX_PIN_CELLS`.
    #[must_use]
    pub fn new(widget_id: u64, label: impl Into<String>, length: usize) -> Self {
        let len = length.clamp(MIN_PIN_CELLS, MAX_PIN_CELLS);
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_PIN_LABEL_BYTES),
            cells: vec![None; len],
            cursor: 0,
            masked: true,
            alphanumeric: false,
            disabled: false,
            invalid: false,
            focused: false,
        }
    }

    /// Controls whether filled cells display as `[*]` instead of clear text.
    #[must_use]
    pub const fn with_masked(mut self, masked: bool) -> Self {
        self.masked = masked;
        self
    }

    /// Allows ASCII letters (uppercased) in addition to digits when `true`.
    #[must_use]
    pub const fn with_alphanumeric(mut self, alphanumeric: bool) -> Self {
        self.alphanumeric = alphanumeric;
        self
    }

    /// Disables edits when `true`.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Marks the current input invalid when `true`.
    #[must_use]
    pub const fn with_invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Updates keyboard focus state.
    pub const fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> u64 {
        self.widget_id
    }

    /// Borrows the sanitized label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Returns the total number of cells.
    #[must_use]
    pub fn length(&self) -> usize {
        self.cells.len()
    }

    /// Returns the active cell index.
    #[must_use]
    pub const fn cursor(&self) -> usize {
        self.cursor
    }

    /// Reports whether filled cells are masked.
    #[must_use]
    pub const fn is_masked(&self) -> bool {
        self.masked
    }

    /// Reports whether edits are disabled.
    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Reports whether input is flagged invalid.
    #[must_use]
    pub const fn is_invalid(&self) -> bool {
        self.invalid
    }

    /// Reports whether the input holds focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Returns how many cells currently hold a character.
    #[must_use]
    pub fn filled_count(&self) -> usize {
        self.cells.iter().filter(|c| c.is_some()).count()
    }

    /// Reports whether every cell is filled.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.filled_count() == self.cells.len()
    }

    /// Collects entered characters in cell order.
    #[must_use]
    pub fn value_string(&self) -> String {
        self.cells.iter().filter_map(|c| *c).collect()
    }

    /// Inserts one accepted character at the active cursor and advances if possible.
    pub fn push_char(&mut self, ch: char) -> bool {
        if self.disabled {
            return false;
        }
        let accepted = if ch.is_ascii_digit() {
            ch
        } else if self.alphanumeric && ch.is_ascii_alphabetic() {
            ch.to_ascii_uppercase()
        } else {
            return false;
        };
        if let Some(slot) = self.cells.get_mut(self.cursor) {
            *slot = Some(accepted);
            if self.cursor + 1 < self.cells.len() {
                self.cursor += 1;
            }
            return true;
        }
        false
    }

    /// Deletes the current cell if filled, otherwise steps back and clears the prior cell.
    pub fn backspace(&mut self) -> bool {
        if self.disabled {
            return false;
        }
        if self.cells.get(self.cursor).and_then(|c| *c).is_some() {
            self.cells[self.cursor] = None;
            return true;
        }
        if self.cursor > 0 {
            self.cursor -= 1;
            self.cells[self.cursor] = None;
            return true;
        }
        false
    }

    /// Clears every cell and resets the cursor to `0`.
    pub fn clear(&mut self) {
        if self.disabled {
            return;
        }
        self.cells.fill(None);
        self.cursor = 0;
    }

    /// Moves the active cursor by `delta`, clamped to `0..length()`.
    pub fn move_cursor(&mut self, delta: isize) -> bool {
        if self.disabled || delta == 0 {
            return false;
        }
        let max_idx = self.cells.len().saturating_sub(1) as isize;
        let next = (self.cursor as isize)
            .saturating_add(delta)
            .clamp(0, max_idx) as usize;
        if next == self.cursor {
            return false;
        }
        self.cursor = next;
        true
    }

    /// Formats cells with non-color ASCII tokens such as `[*] [*] [>] [_]`.
    #[must_use]
    pub fn format_cells(&self) -> String {
        let mut out = String::with_capacity(self.cells.len() * 4);
        for (idx, cell) in self.cells.iter().enumerate() {
            if idx > 0 {
                out.push(' ');
            }
            let is_cur = self.focused && idx == self.cursor && !self.disabled;
            match cell {
                Some(ch) if self.masked => {
                    let _ = ch;
                    out.push_str("[*]");
                }
                Some(ch) => {
                    out.push('[');
                    out.push(*ch);
                    out.push(']');
                }
                None if is_cur => out.push_str("[>]"),
                None => out.push_str("[_]"),
            }
        }
        out
    }
}

/// Visual layout pattern for [`SkeletonPlaceholderModel`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SkeletonVariant {
    #[default]
    Lines,
    Card,
    TableRows,
    MediaRow,
}

/// Non-animated deterministic loading skeleton (`0` timers, `0 Hz`, `0` Band 2 ops).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkeletonPlaceholderModel {
    widget_id: u64,
    label: String,
    variant: SkeletonVariant,
    rows: usize,
    active: bool,
}

impl SkeletonPlaceholderModel {
    /// Creates an active [`SkeletonPlaceholderModel`] clamped to `1..=MAX_SKELETON_ROWS`.
    #[must_use]
    pub fn new(
        widget_id: u64,
        label: impl Into<String>,
        variant: SkeletonVariant,
        rows: usize,
    ) -> Self {
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_SKELETON_LABEL_BYTES),
            variant,
            rows: rows.clamp(1, MAX_SKELETON_ROWS),
            active: true,
        }
    }

    /// Returns the deterministic staggered bar width in basis points (`0..=10_000`).
    #[must_use]
    pub const fn row_width_bps(idx: usize) -> u16 {
        STAGGERED_BPS[idx % STAGGERED_BPS.len()]
    }

    /// Shows or hides the skeleton output.
    #[must_use]
    pub const fn with_active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Toggles whether the skeleton is active.
    pub fn set_active(&mut self, active: bool) {
        self.active = active;
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> u64 {
        self.widget_id
    }

    /// Borrows the sanitized status label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Returns the layout variant.
    #[must_use]
    pub const fn variant(&self) -> SkeletonVariant {
        self.variant
    }

    /// Returns the row count.
    #[must_use]
    pub const fn rows(&self) -> usize {
        self.rows
    }

    /// Reports whether the skeleton emits placeholder geometry.
    #[must_use]
    pub const fn is_active(&self) -> bool {
        self.active
    }
}
