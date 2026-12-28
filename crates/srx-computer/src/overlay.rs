//! Visual action overlays and `INV-GUI-10` redaction masks for `srx-computer`.

use crate::guard::{MAX_POINTER_COORD, is_blocked_window};
use crate::types::{ComputerError, InputEvent, WindowInfo};
use serde::{Deserialize, Serialize};

/// Maximum concurrent annotations retained inside one [`OverlayTracker`].
pub const MAX_OVERLAY_ANNOTATIONS: usize = 32;
/// Maximum persistent redaction masks retained so `EmergencyStopBanner` always has a reserved slot.
pub const MAX_REDACTED_WINDOWS: usize = MAX_OVERLAY_ANNOTATIONS - 1;
/// Maximum byte length allowed for one sanitized overlay label.
pub const MAX_OVERLAY_LABEL_BYTES: usize = 128;
/// Default lifetime for transient input annotations (`3 s`).
pub const DEFAULT_OVERLAY_TTL_NS: i64 = 3_000_000_000;
/// Maximum permitted lifetime for transient input annotations (`60 s`).
pub const MAX_OVERLAY_TTL_NS: i64 = 60_000_000_000;

/// Screen-space rectangle for one overlay highlight or redaction mask.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OverlayRect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl OverlayRect {
    /// Validates coordinate bounds, non-zero dimensions, and overflow safety.
    pub fn validate(&self) -> Result<(), ComputerError> {
        let max_u32 = MAX_POINTER_COORD as u32;
        if self.x < -MAX_POINTER_COORD
            || self.x > MAX_POINTER_COORD
            || self.y < -MAX_POINTER_COORD
            || self.y > MAX_POINTER_COORD
            || self.width == 0
            || self.height == 0
            || self.width > max_u32
            || self.height > max_u32
        {
            return Err(ComputerError::PolicyDenied(
                "invalid overlay rect bounds or dimensions".to_owned(),
            ));
        }
        let max_i64 = i64::from(MAX_POINTER_COORD);
        let right = i64::from(self.x).checked_add(i64::from(self.width));
        let bottom = i64::from(self.y).checked_add(i64::from(self.height));
        match (right, bottom) {
            (Some(r), Some(b)) if r <= max_i64 * 2 && b <= max_i64 * 2 => Ok(()),
            _ => Err(ComputerError::PolicyDenied(
                "overlay rect overflows coordinate space".to_owned(),
            )),
        }
    }
}

/// Visual overlay annotation category rendered on the desktop surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OverlayAnnotationKind {
    ActiveBorder,
    PointerTarget,
    ClickRipple,
    KeypressBadge,
    RedactedRegion,
    EmergencyStopBanner,
}

impl OverlayAnnotationKind {
    const fn is_persistent(self) -> bool {
        matches!(self, Self::RedactedRegion | Self::EmergencyStopBanner)
    }
}

/// One typed overlay annotation inside an [`OverlayScene`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OverlayAnnotation {
    pub id: u64,
    pub kind: OverlayAnnotationKind,
    pub window_id: Option<u64>,
    pub rect: Option<OverlayRect>,
    pub label: String,
    pub created_ns: i64,
    pub expires_ns: Option<i64>,
}

/// Immutable snapshot describing the current `srx-computer` overlay state.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OverlayScene {
    pub revision: u64,
    pub active: bool,
    pub emergency_stop_active: bool,
    pub cedar_modal_paused: bool,
    pub grant_badge: Option<String>,
    pub pointer_pos: Option<(i32, i32)>,
    pub annotations: Vec<OverlayAnnotation>,
}

/// Strips control and invisible BiDi characters, trims, and truncates safely to UTF-8 boundaries.
#[must_use]
pub fn sanitize_overlay_label(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .filter(|c| !c.is_control() && !crate::is_invisible_format(*c))
        .collect();
    let trimmed = cleaned.trim();
    if trimmed.len() <= MAX_OVERLAY_LABEL_BYTES {
        return trimmed.to_owned();
    }
    let mut end = MAX_OVERLAY_LABEL_BYTES;
    while end > 0 && !trimmed.is_char_boundary(end) {
        end -= 1;
    }
    trimmed[..end].to_owned()
}

/// Bounded state tracker for visual action overlays and `INV-GUI-10` redaction masks.
#[derive(Clone, Debug, Default)]
pub struct OverlayTracker {
    revision: u64,
    next_id: u64,
    active: bool,
    emergency_stop_active: bool,
    cedar_modal_paused: bool,
    grant_badge: Option<String>,
    pointer_pos: Option<(i32, i32)>,
    annotations: Vec<OverlayAnnotation>,
}

impl OverlayTracker {
    /// Creates an empty, inactive overlay tracker.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn bump_revision(&mut self) {
        self.revision = self.revision.saturating_add(1);
    }

    fn alloc_id(&mut self) -> u64 {
        self.next_id = self.next_id.saturating_add(1);
        self.next_id
    }

    fn prune_expired(&mut self, now_ns: i64) {
        let before = self.annotations.len();
        self.annotations.retain(|ann| match ann.expires_ns {
            Some(exp) => exp > now_ns,
            None => true,
        });
        if self.annotations.len() != before {
            self.bump_revision();
        }
    }

    fn make_room_for_transient(&mut self) -> bool {
        if self.annotations.len() < MAX_OVERLAY_ANNOTATIONS {
            return true;
        }
        if let Some(idx) = self
            .annotations
            .iter()
            .position(|a| !a.kind.is_persistent())
        {
            self.annotations.remove(idx);
            return true;
        }
        false
    }

    /// Marks computer control active and records the sanitized grant badge plus border.
    pub fn set_active(&mut self, grant_id: &str, now_ns: i64) {
        self.prune_expired(now_ns);
        if self.emergency_stop_active {
            self.active = false;
            return;
        }
        self.active = true;
        self.grant_badge = Some(sanitize_overlay_label(grant_id));
        self.annotations
            .retain(|a| a.kind != OverlayAnnotationKind::ActiveBorder);
        if self.make_room_for_transient() {
            let id = self.alloc_id();
            self.annotations.push(OverlayAnnotation {
                id,
                kind: OverlayAnnotationKind::ActiveBorder,
                window_id: None,
                rect: None,
                label: "control:active".to_owned(),
                created_ns: now_ns,
                expires_ns: None,
            });
        }
        self.bump_revision();
    }

    /// Marks computer control disabled, clearing transient annotations while keeping redaction masks.
    pub fn set_disabled(&mut self, _now_ns: i64) {
        self.active = false;
        self.grant_badge = None;
        self.pointer_pos = None;
        self.annotations.retain(|a| a.kind.is_persistent());
        self.bump_revision();
    }

    /// Records whether a `Cedar` approval modal currently pauses control.
    pub fn set_cedar_modal_paused(&mut self, paused: bool) {
        if self.cedar_modal_paused != paused {
            self.cedar_modal_paused = paused;
            self.bump_revision();
        }
    }

    /// Latches the persistent emergency-stop banner overlay.
    pub fn latch_emergency_stop(&mut self, now_ns: i64) {
        self.prune_expired(now_ns);
        self.emergency_stop_active = true;
        self.active = false;
        self.grant_badge = None;
        self.pointer_pos = None;
        self.annotations.retain(|a| a.kind.is_persistent());
        if !self
            .annotations
            .iter()
            .any(|a| a.kind == OverlayAnnotationKind::EmergencyStopBanner)
            && self.annotations.len() < MAX_OVERLAY_ANNOTATIONS
        {
            let id = self.alloc_id();
            self.annotations.push(OverlayAnnotation {
                id,
                kind: OverlayAnnotationKind::EmergencyStopBanner,
                window_id: None,
                rect: None,
                label: "estop:latched".to_owned(),
                created_ns: now_ns,
                expires_ns: None,
            });
        }
        self.bump_revision();
    }

    /// Clears the emergency-stop banner after explicit human reset.
    pub fn clear_emergency_stop(&mut self) {
        self.emergency_stop_active = false;
        self.annotations
            .retain(|a| a.kind != OverlayAnnotationKind::EmergencyStopBanner);
        self.bump_revision();
    }

    /// Records one redacted window region; blocked `INV-GUI-10` windows are auto-tagged.
    pub fn register_redacted_window(
        &mut self,
        window: &WindowInfo,
        rect: OverlayRect,
        now_ns: i64,
    ) -> Result<u64, ComputerError> {
        self.prune_expired(now_ns);
        rect.validate()?;
        let label = if is_blocked_window(window).is_some() {
            "redacted:inv-gui-10".to_owned()
        } else {
            "redacted:operator".to_owned()
        };
        if let Some(existing) = self.annotations.iter_mut().find(|a| {
            a.kind == OverlayAnnotationKind::RedactedRegion && a.window_id == Some(window.window_id)
        }) {
            existing.rect = Some(rect);
            existing.label = label;
            existing.created_ns = now_ns;
            let id = existing.id;
            self.bump_revision();
            return Ok(id);
        }
        let redacted_count = self
            .annotations
            .iter()
            .filter(|a| a.kind == OverlayAnnotationKind::RedactedRegion)
            .count();
        if redacted_count >= MAX_REDACTED_WINDOWS {
            return Err(ComputerError::PolicyDenied(format!(
                "redacted window limit {MAX_REDACTED_WINDOWS} reached"
            )));
        }
        if !self.make_room_for_transient() {
            return Err(ComputerError::PolicyDenied(format!(
                "overlay annotation limit {MAX_OVERLAY_ANNOTATIONS} reached"
            )));
        }
        let id = self.alloc_id();
        self.annotations.push(OverlayAnnotation {
            id,
            kind: OverlayAnnotationKind::RedactedRegion,
            window_id: Some(window.window_id),
            rect: Some(rect),
            label,
            created_ns: now_ns,
            expires_ns: None,
        });
        self.bump_revision();
        Ok(id)
    }

    /// Removes any redaction mask bound to `window_id`.
    pub fn clear_redacted_window(&mut self, window_id: u64) {
        let before = self.annotations.len();
        self.annotations.retain(|a| {
            !(a.kind == OverlayAnnotationKind::RedactedRegion && a.window_id == Some(window_id))
        });
        if self.annotations.len() != before {
            self.bump_revision();
        }
    }

    /// Records a transient visual indicator for a dispatched synthetic [`InputEvent`].
    pub fn record_input_event(
        &mut self,
        window_id: u64,
        event: &InputEvent,
        now_ns: i64,
        ttl_ns: i64,
    ) {
        self.prune_expired(now_ns);
        let clamped_ttl = ttl_ns.clamp(1, MAX_OVERLAY_TTL_NS);
        let expires_ns = now_ns.saturating_add(clamped_ttl);
        let (kind, label) = match event {
            InputEvent::PointerMove { x, y } => {
                let cx = (*x).clamp(-MAX_POINTER_COORD, MAX_POINTER_COORD);
                let cy = (*y).clamp(-MAX_POINTER_COORD, MAX_POINTER_COORD);
                self.pointer_pos = Some((cx, cy));
                (
                    OverlayAnnotationKind::PointerTarget,
                    format!("move:({cx},{cy})"),
                )
            }
            InputEvent::PointerClick { button } => (
                OverlayAnnotationKind::ClickRipple,
                format!("click:{button}"),
            ),
            InputEvent::KeyPress { key_code, .. } => (
                OverlayAnnotationKind::KeypressBadge,
                format!("key:0x{key_code:04X}"),
            ),
        };
        if self.make_room_for_transient() {
            let id = self.alloc_id();
            self.annotations.push(OverlayAnnotation {
                id,
                kind,
                window_id: Some(window_id),
                rect: None,
                label: sanitize_overlay_label(&label),
                created_ns: now_ns,
                expires_ns: Some(expires_ns),
            });
        }
        self.bump_revision();
    }

    /// Prunes expired transient annotations and returns an immutable [`OverlayScene`].
    pub fn snapshot(&mut self, now_ns: i64) -> OverlayScene {
        self.prune_expired(now_ns);
        OverlayScene {
            revision: self.revision,
            active: self.active,
            emergency_stop_active: self.emergency_stop_active,
            cedar_modal_paused: self.cedar_modal_paused,
            grant_badge: self.grant_badge.clone(),
            pointer_pos: self.pointer_pos,
            annotations: self.annotations.clone(),
        }
    }
}
