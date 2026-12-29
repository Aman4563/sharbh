//! Code-level Prangri M3B Batch 8 control models (`58`-widget catalog parity).
//!
//! Pure Rust, `#![forbid(unsafe_code)]`, `wasm32`-clean, and zero Cargo edge into `./prangri/`.

use crate::controls::sanitize_scrubbed_bounded;

/// Hard upper bound on UTF-8 bytes retained for hotkey labels and key names.
pub const MAX_HOTKEY_LABEL_BYTES: usize = 64;

/// Maximum selectable rating scale (`1..=10`).
pub const MAX_RATING_STARS: u8 = 10;

/// Hard upper bound on UTF-8 bytes retained for rating labels.
pub const MAX_RATING_LABEL_BYTES: usize = 128;

/// Hard upper bound on UTF-8 bytes retained for time input labels.
pub const MAX_TIME_LABEL_BYTES: usize = 128;

/// Recorded modifier and key chord.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyBinding {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub meta: bool,
    pub key_label: String,
}

impl KeyBinding {
    /// Creates a sanitized [`KeyBinding`].
    #[must_use]
    pub fn new(
        ctrl: bool,
        alt: bool,
        shift: bool,
        meta: bool,
        key_label: impl Into<String>,
    ) -> Self {
        Self {
            ctrl,
            alt,
            shift,
            meta,
            key_label: sanitize_scrubbed_bounded(&key_label.into(), MAX_HOTKEY_LABEL_BYTES),
        }
    }

    /// Formats the binding chord such as `"Ctrl+Shift+P"`.
    #[must_use]
    pub fn format_chord(&self) -> String {
        let mut parts = Vec::with_capacity(5);
        if self.ctrl {
            parts.push("Ctrl".to_owned());
        }
        if self.alt {
            parts.push("Alt".to_owned());
        }
        if self.shift {
            parts.push("Shift".to_owned());
        }
        if self.meta {
            parts.push("Meta".to_owned());
        }
        parts.push(self.key_label.clone());
        parts.join("+")
    }
}

/// Interactive keybinding capture model (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HotkeyRecorderModel {
    widget_id: u64,
    label: String,
    binding: Option<KeyBinding>,
    recording: bool,
    allow_clear: bool,
    disabled: bool,
    focused: bool,
}

impl HotkeyRecorderModel {
    /// Creates a [`HotkeyRecorderModel`] with an optional sanitized initial binding.
    #[must_use]
    pub fn new(widget_id: u64, label: impl Into<String>, binding: Option<KeyBinding>) -> Self {
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_HOTKEY_LABEL_BYTES),
            binding: binding.map(|mut b| {
                b.key_label = sanitize_scrubbed_bounded(&b.key_label, MAX_HOTKEY_LABEL_BYTES);
                b
            }),
            recording: false,
            allow_clear: true,
            disabled: false,
            focused: false,
        }
    }

    /// Controls whether clearing the binding while idle is permitted.
    #[must_use]
    pub const fn with_allow_clear(mut self, allow_clear: bool) -> Self {
        self.allow_clear = allow_clear;
        self
    }

    /// Disables recording and clearing when `true`.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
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

    /// Borrows the current recorded binding, if any.
    #[must_use]
    pub const fn binding(&self) -> Option<&KeyBinding> {
        self.binding.as_ref()
    }

    /// Reports whether key capture is active.
    #[must_use]
    pub const fn is_recording(&self) -> bool {
        self.recording
    }

    /// Reports whether clearing the binding is allowed.
    #[must_use]
    pub const fn allow_clear(&self) -> bool {
        self.allow_clear
    }

    /// Reports whether recording and clearing are disabled.
    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Reports whether this recorder holds focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Returns the human-readable display string for the current state or chord.
    #[must_use]
    pub fn display_chord(&self) -> String {
        if self.recording {
            "[Press keys...]".to_owned()
        } else if let Some(b) = &self.binding {
            b.format_chord()
        } else {
            "[Unbound]".to_owned()
        }
    }

    /// Enters active capture mode unless disabled.
    pub const fn begin_recording(&mut self) -> bool {
        if self.disabled {
            return false;
        }
        self.recording = true;
        true
    }

    /// Sanitizes and stores `binding`, rejecting empty `key_label`, and exits capture mode.
    pub fn record_binding(&mut self, binding: KeyBinding) -> bool {
        if self.disabled {
            return false;
        }
        let cleaned = sanitize_scrubbed_bounded(&binding.key_label, MAX_HOTKEY_LABEL_BYTES);
        let trimmed = cleaned.trim();
        if trimmed.is_empty() {
            return false;
        }
        self.binding = Some(KeyBinding {
            ctrl: binding.ctrl,
            alt: binding.alt,
            shift: binding.shift,
            meta: binding.meta,
            key_label: trimmed.to_owned(),
        });
        self.recording = false;
        true
    }

    /// Cancels active capture mode without altering the stored binding.
    pub const fn cancel_recording(&mut self) -> bool {
        if !self.recording {
            return false;
        }
        self.recording = false;
        true
    }

    /// Clears the recorded binding when allowed and not disabled.
    pub fn clear_binding(&mut self) -> bool {
        if self.disabled || !self.allow_clear || self.binding.is_none() {
            return false;
        }
        self.binding = None;
        true
    }
}

/// Accessible star/score rating selector (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RatingControlModel {
    widget_id: u64,
    label: String,
    value: u8,
    max_stars: u8,
    allow_clear: bool,
    disabled: bool,
    read_only: bool,
    focused: bool,
}

impl RatingControlModel {
    /// Creates a [`RatingControlModel`] clamped to `1..=MAX_RATING_STARS`.
    #[must_use]
    pub fn new(widget_id: u64, label: impl Into<String>, max_stars: u8, value: u8) -> Self {
        let max = max_stars.clamp(1, MAX_RATING_STARS);
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_RATING_LABEL_BYTES),
            value: value.min(max),
            max_stars: max,
            allow_clear: true,
            disabled: false,
            read_only: false,
            focused: false,
        }
    }

    /// Controls whether `0` is allowed; raises `0` to `1` when disallowed.
    #[must_use]
    pub const fn with_allow_clear(mut self, allow_clear: bool) -> Self {
        self.allow_clear = allow_clear;
        if !allow_clear && self.value == 0 {
            self.value = 1;
        }
        self
    }

    /// Disables keyboard updates when `true`.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Marks the control read-only when `true`.
    #[must_use]
    pub const fn with_read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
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

    /// Returns the active score (`0..=max_stars`).
    #[must_use]
    pub const fn value(&self) -> u8 {
        self.value
    }

    /// Returns the maximum star count.
    #[must_use]
    pub const fn max_stars(&self) -> u8 {
        self.max_stars
    }

    /// Reports whether clearing to `0` is allowed.
    #[must_use]
    pub const fn allow_clear(&self) -> bool {
        self.allow_clear
    }

    /// Reports whether the control is disabled.
    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Reports whether the control is read-only.
    #[must_use]
    pub const fn is_read_only(&self) -> bool {
        self.read_only
    }

    /// Reports whether the control holds focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Formats non-color ASCII star cells plus numeric fraction.
    #[must_use]
    pub fn format_stars(&self) -> String {
        let mut out = String::new();
        for i in 1..=self.max_stars {
            if self.disabled {
                out.push_str("[-]");
            } else if i <= self.value {
                out.push_str("[*]");
            } else {
                out.push_str("[ ]");
            }
        }
        out.push_str(&format!(" ({}/{})", self.value, self.max_stars));
        out
    }

    /// Sets the score clamped to `min_value..=max_stars` unless disabled or read-only.
    pub fn set_value(&mut self, value: u8) -> bool {
        if self.disabled || self.read_only {
            return false;
        }
        let min_v = u8::from(!self.allow_clear);
        let next = value.clamp(min_v, self.max_stars);
        if next == self.value {
            return false;
        }
        self.value = next;
        true
    }

    /// Steps the score by `delta`, clamped to `min_value..=max_stars`.
    pub fn step(&mut self, delta: i8) -> bool {
        if self.disabled || self.read_only || delta == 0 {
            return false;
        }
        let min_v = i16::from(u8::from(!self.allow_clear));
        let next = (i16::from(self.value) + i16::from(delta))
            .clamp(min_v, i16::from(self.max_stars)) as u8;
        if next == self.value {
            return false;
        }
        self.value = next;
        true
    }

    /// Jumps to the minimum allowed score.
    pub const fn jump_min(&mut self) -> bool {
        if self.disabled || self.read_only {
            return false;
        }
        let min_v = if self.allow_clear { 0 } else { 1 };
        if self.value == min_v {
            return false;
        }
        self.value = min_v;
        true
    }

    /// Jumps to `max_stars`.
    pub const fn jump_max(&mut self) -> bool {
        if self.disabled || self.read_only || self.value == self.max_stars {
            return false;
        }
        self.value = self.max_stars;
        true
    }
}

/// Active segment cursor inside [`TimeInputModel`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TimeFieldSegment {
    #[default]
    Hour,
    Minute,
    Second,
}

impl TimeFieldSegment {
    /// Returns the short ASCII segment badge (`[H]`, `[M]`, `[S]`).
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Hour => "[H]",
            Self::Minute => "[M]",
            Self::Second => "[S]",
        }
    }
}

/// Clamped wall-clock time (`00:00:00..=23:59:59`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TimeValue {
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

impl TimeValue {
    /// Creates a clamped [`TimeValue`].
    #[must_use]
    pub const fn new(hour: u8, minute: u8, second: u8) -> Self {
        Self {
            hour: if hour > 23 { 23 } else { hour },
            minute: if minute > 59 { 59 } else { minute },
            second: if second > 59 { 59 } else { second },
        }
    }

    /// Returns total seconds since midnight (`0..=86_399`).
    #[must_use]
    pub const fn total_seconds(self) -> u32 {
        (self.hour as u32) * 3_600 + (self.minute as u32) * 60 + (self.second as u32)
    }

    /// Formats this time in 24-hour `HH:MM` or `HH:MM:SS` notation.
    #[must_use]
    pub fn format_24h(self, show_seconds: bool) -> String {
        if show_seconds {
            format!("{:02}:{:02}:{:02}", self.hour, self.minute, self.second)
        } else {
            format!("{:02}:{:02}", self.hour, self.minute)
        }
    }

    /// Formats this time in 12-hour `HH:MM AM/PM` or `HH:MM:SS AM/PM` notation.
    #[must_use]
    pub fn format_12h(self, show_seconds: bool) -> String {
        let suffix = if self.hour >= 12 { "PM" } else { "AM" };
        let h12 = match self.hour % 12 {
            0 => 12,
            h => h,
        };
        if show_seconds {
            format!("{h12:02}:{:02}:{:02} {suffix}", self.minute, self.second)
        } else {
            format!("{h12:02}:{:02} {suffix}", self.minute)
        }
    }
}

/// Keyboard-accessible segmented time picker model (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimeInputModel {
    widget_id: u64,
    label: String,
    value: TimeValue,
    segment: TimeFieldSegment,
    show_seconds: bool,
    use_12h: bool,
    disabled: bool,
    focused: bool,
}

impl TimeInputModel {
    /// Creates a 24-hour [`TimeInputModel`] initialized to `initial`.
    #[must_use]
    pub fn new(widget_id: u64, label: impl Into<String>, initial: TimeValue) -> Self {
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_TIME_LABEL_BYTES),
            value: TimeValue::new(initial.hour, initial.minute, initial.second),
            segment: TimeFieldSegment::Hour,
            show_seconds: true,
            use_12h: false,
            disabled: false,
            focused: false,
        }
    }

    /// Shows or hides the seconds segment, falling back `Second -> Minute` when hidden.
    #[must_use]
    pub const fn with_seconds(mut self, show_seconds: bool) -> Self {
        self.show_seconds = show_seconds;
        if !show_seconds && matches!(self.segment, TimeFieldSegment::Second) {
            self.segment = TimeFieldSegment::Minute;
        }
        self
    }

    /// Switches between 24-hour and 12-hour display notation.
    #[must_use]
    pub const fn with_12h(mut self, use_12h: bool) -> Self {
        self.use_12h = use_12h;
        self
    }

    /// Disables keyboard modification when `true`.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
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

    /// Returns the current [`TimeValue`].
    #[must_use]
    pub const fn value(&self) -> TimeValue {
        self.value
    }

    /// Returns the active edit segment.
    #[must_use]
    pub const fn active_segment(&self) -> TimeFieldSegment {
        self.segment
    }

    /// Reports whether seconds are displayed and editable.
    #[must_use]
    pub const fn show_seconds(&self) -> bool {
        self.show_seconds
    }

    /// Reports whether 12-hour notation is active.
    #[must_use]
    pub const fn use_12h(&self) -> bool {
        self.use_12h
    }

    /// Reports whether editing is disabled.
    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Reports whether this input holds focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Formats the current time using `use_12h` and `show_seconds`.
    #[must_use]
    pub fn format_display(&self) -> String {
        if self.use_12h {
            self.value.format_12h(self.show_seconds)
        } else {
            self.value.format_24h(self.show_seconds)
        }
    }

    /// Sets the current [`TimeValue`] (clamped) unless disabled.
    pub fn set_value(&mut self, value: TimeValue) -> bool {
        if self.disabled {
            return false;
        }
        let next = TimeValue::new(value.hour, value.minute, value.second);
        if next == self.value {
            return false;
        }
        self.value = next;
        true
    }

    /// Switches the active edit segment (ignoring `Second` when hidden or disabled).
    pub const fn set_segment(&mut self, segment: TimeFieldSegment) -> bool {
        if self.disabled || (!self.show_seconds && matches!(segment, TimeFieldSegment::Second)) {
            return false;
        }
        self.segment = segment;
        true
    }

    /// Steps the active segment by `delta` with modulo wraparound (`24` or `60`).
    pub const fn step_segment(&mut self, delta: i8) -> bool {
        if self.disabled || delta == 0 {
            return false;
        }
        match self.segment {
            TimeFieldSegment::Hour => {
                self.value.hour = (self.value.hour as i16 + delta as i16).rem_euclid(24) as u8;
            }
            TimeFieldSegment::Minute => {
                self.value.minute = (self.value.minute as i16 + delta as i16).rem_euclid(60) as u8;
            }
            TimeFieldSegment::Second => {
                self.value.second = (self.value.second as i16 + delta as i16).rem_euclid(60) as u8;
            }
        }
        true
    }

    /// Advances or retreats the active segment cyclically.
    pub const fn move_segment(&mut self, forward: bool) -> bool {
        if self.disabled {
            return false;
        }
        self.segment = match (self.segment, forward, self.show_seconds) {
            (TimeFieldSegment::Hour, true, _) => TimeFieldSegment::Minute,
            (TimeFieldSegment::Minute, true, true) => TimeFieldSegment::Second,
            (TimeFieldSegment::Minute, true, false) => TimeFieldSegment::Hour,
            (TimeFieldSegment::Second, true, _) => TimeFieldSegment::Hour,
            (TimeFieldSegment::Hour, false, true) => TimeFieldSegment::Second,
            (TimeFieldSegment::Hour, false, false) => TimeFieldSegment::Minute,
            (TimeFieldSegment::Minute, false, _) => TimeFieldSegment::Hour,
            (TimeFieldSegment::Second, false, _) => TimeFieldSegment::Minute,
        };
        true
    }
}
