//! Code-level Prangri M3B Batch 7 control models (`53`-widget catalog parity).
//!
//! Pure Rust, `#![forbid(unsafe_code)]`, `wasm32`-clean, and zero Cargo edge into `./prangri/`.

use crate::controls::sanitize_scrubbed_bounded;

/// Hard upper bound on swatches retained inside one [`ColorSwatchPickerModel`].
pub const MAX_COLOR_SWATCHES: usize = 32;

/// Hard upper bound on UTF-8 bytes retained for one swatch label.
pub const MAX_SWATCH_LABEL_BYTES: usize = 48;

/// Hard upper bound on grid columns in one [`ColorSwatchPickerModel`].
pub const MAX_SWATCH_COLUMNS: usize = 8;

/// Minimum supported Gregorian calendar year (`1970`).
pub const MIN_CALENDAR_YEAR: u16 = 1970;

/// Maximum supported Gregorian calendar year (`2100`).
pub const MAX_CALENDAR_YEAR: u16 = 2100;

/// Hard upper bound on UTF-8 bytes retained for calendar labels.
pub const MAX_CALENDAR_LABEL_BYTES: usize = 128;

/// One selectable `0xAARRGGBB` swatch entry with non-color hex label.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColorSwatch {
    pub id: u64,
    pub label: String,
    pub argb: u32,
    pub disabled: bool,
}

impl ColorSwatch {
    /// Creates an enabled sanitized [`ColorSwatch`].
    #[must_use]
    pub fn new(id: u64, label: impl Into<String>, argb: u32) -> Self {
        Self {
            id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_SWATCH_LABEL_BYTES),
            argb,
            disabled: false,
        }
    }

    /// Marks this swatch disabled so navigation skips it.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Formats the RGB channels as uppercase `#RRGGBB`.
    #[must_use]
    pub fn hex_rgb(&self) -> String {
        format!("#{:06X}", self.argb & 0x00FF_FFFF)
    }

    /// Formats a non-color marker incorporating the uppercase `#RRGGBB` code.
    #[must_use]
    pub fn format_marker(&self, selected: bool) -> String {
        let hex = self.hex_rgb();
        if self.disabled {
            format!("[-] {hex}")
        } else if selected {
            format!("[*{hex}*]")
        } else {
            hex
        }
    }
}

/// CVD-safe 2D color swatch selector (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColorSwatchPickerModel {
    widget_id: u64,
    label: String,
    swatches: Vec<ColorSwatch>,
    columns: usize,
    active: usize,
    selected: Option<usize>,
    focused: bool,
}

impl ColorSwatchPickerModel {
    /// Creates a [`ColorSwatchPickerModel`] capped at `MAX_COLOR_SWATCHES` and `1..=MAX_SWATCH_COLUMNS`.
    #[must_use]
    pub fn new(
        widget_id: u64,
        label: impl Into<String>,
        mut swatches: Vec<ColorSwatch>,
        columns: usize,
    ) -> Self {
        swatches.truncate(MAX_COLOR_SWATCHES);
        for sw in &mut swatches {
            sw.label = sanitize_scrubbed_bounded(&sw.label, MAX_SWATCH_LABEL_BYTES);
        }
        let active = swatches.iter().position(|s| !s.disabled).unwrap_or(0);
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_SWATCH_LABEL_BYTES),
            swatches,
            columns: columns.clamp(1, MAX_SWATCH_COLUMNS),
            active,
            selected: None,
            focused: false,
        }
    }

    /// Sets the initially selected swatch index if enabled.
    #[must_use]
    pub fn with_selected(mut self, index: usize) -> Self {
        if self.swatches.get(index).is_some_and(|s| !s.disabled) {
            self.selected = Some(index);
            self.active = index;
        }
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

    /// Borrows the sanitized picker label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Borrows retained swatches.
    #[must_use]
    pub fn swatches(&self) -> &[ColorSwatch] {
        &self.swatches
    }

    /// Returns the configured column count.
    #[must_use]
    pub const fn columns(&self) -> usize {
        self.columns
    }

    /// Returns the selected swatch index, if any.
    #[must_use]
    pub const fn selected_index(&self) -> Option<usize> {
        self.selected
    }

    /// Returns the active keyboard swatch index.
    #[must_use]
    pub const fn active_index(&self) -> usize {
        self.active
    }

    /// Borrows the selected swatch, if any.
    #[must_use]
    pub fn selected_swatch(&self) -> Option<&ColorSwatch> {
        self.selected.and_then(|i| self.swatches.get(i))
    }

    /// Reports whether this picker holds focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    fn step_enabled(&mut self, delta: isize) -> bool {
        let len = self.swatches.len();
        if len == 0 || delta == 0 {
            return false;
        }
        let mut idx = self.active as isize;
        loop {
            idx += delta;
            if idx < 0 || idx >= len as isize {
                return false;
            }
            if self.swatches.get(idx as usize).is_some_and(|s| !s.disabled) {
                self.active = idx as usize;
                return true;
            }
        }
    }

    /// Moves focus one swatch left or right, skipping disabled entries.
    pub fn move_horizontal(&mut self, forward: bool) -> bool {
        self.step_enabled(if forward { 1 } else { -1 })
    }

    /// Moves focus one row up or down (`±columns`), skipping disabled entries.
    pub fn move_vertical(&mut self, down: bool) -> bool {
        let step = self.columns as isize;
        self.step_enabled(if down { step } else { -step })
    }

    /// Selects the active swatch if enabled.
    pub fn select_active(&mut self) -> Option<usize> {
        if self.swatches.get(self.active).is_some_and(|s| !s.disabled) {
            self.selected = Some(self.active);
            Some(self.active)
        } else {
            None
        }
    }

    /// Selects swatch `idx` if valid and enabled.
    pub fn select_index(&mut self, idx: usize) -> bool {
        if self.swatches.get(idx).is_some_and(|s| !s.disabled) {
            self.active = idx;
            self.selected = Some(idx);
            true
        } else {
            false
        }
    }
}

/// Returns `true` when `year` is a Gregorian leap year.
#[must_use]
pub const fn is_leap_year(year: u16) -> bool {
    (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400)
}

/// Returns the number of days in `month` (`1..=12`) for `year`.
#[must_use]
pub const fn days_in_month(year: u16, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

/// Returns day of week (`0 = Sun..=6 = Sat`) using Sakamoto's pure-integer algorithm.
#[must_use]
pub const fn weekday_sun0(year: u16, month: u8, day: u8) -> u8 {
    const OFFSETS: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let m = if month < 1 {
        1
    } else if month > 12 {
        12
    } else {
        month
    };
    let y = if m < 3 {
        year.saturating_sub(1) as i32
    } else {
        year as i32
    };
    let sum = y + y / 4 - y / 100 + y / 400 + OFFSETS[(m - 1) as usize] + day as i32;
    sum.rem_euclid(7) as u8
}

/// Clamped pure-integer Gregorian calendar date (`1970-01-01..=2100-12-31`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CalendarDate {
    pub year: u16,
    pub month: u8,
    pub day: u8,
}

impl CalendarDate {
    /// Creates a normalized [`CalendarDate`] clamped to valid year, month, and day bounds.
    #[must_use]
    pub const fn new(year: u16, month: u8, day: u8) -> Self {
        let y = if year < MIN_CALENDAR_YEAR {
            MIN_CALENDAR_YEAR
        } else if year > MAX_CALENDAR_YEAR {
            MAX_CALENDAR_YEAR
        } else {
            year
        };
        let m = if month < 1 {
            1
        } else if month > 12 {
            12
        } else {
            month
        };
        let dim = days_in_month(y, m);
        let d = if day < 1 {
            1
        } else if day > dim {
            dim
        } else {
            day
        };
        Self {
            year: y,
            month: m,
            day: d,
        }
    }

    /// Shifts this date by `delta_days`, clamping to `MIN_CALENDAR_YEAR..=MAX_CALENDAR_YEAR`.
    #[must_use]
    pub fn add_days(self, delta_days: i32) -> Self {
        let mut cur = self;
        let mut remaining = delta_days;
        while remaining > 0 {
            let dim = days_in_month(cur.year, cur.month);
            if cur.day < dim {
                let step = remaining.min(i32::from(dim - cur.day));
                cur.day += step as u8;
                remaining -= step;
            } else if cur.month < 12 {
                cur.month += 1;
                cur.day = 1;
                remaining -= 1;
            } else if cur.year < MAX_CALENDAR_YEAR {
                cur.year += 1;
                cur.month = 1;
                cur.day = 1;
                remaining -= 1;
            } else {
                break;
            }
        }
        while remaining < 0 {
            if cur.day > 1 {
                let step = (-remaining).min(i32::from(cur.day - 1));
                cur.day -= step as u8;
                remaining += step;
            } else if cur.month > 1 {
                cur.month -= 1;
                cur.day = days_in_month(cur.year, cur.month);
                remaining += 1;
            } else if cur.year > MIN_CALENDAR_YEAR {
                cur.year -= 1;
                cur.month = 12;
                cur.day = 31;
                remaining += 1;
            } else {
                break;
            }
        }
        cur
    }

    /// Shifts this date by `delta_months`, clamping day to the target month's length.
    #[must_use]
    pub fn add_months(self, delta_months: i32) -> Self {
        let total = i32::from(self.year)
            .saturating_mul(12)
            .saturating_add(i32::from(self.month - 1))
            .saturating_add(delta_months);
        let min_total = i32::from(MIN_CALENDAR_YEAR) * 12;
        let max_total = i32::from(MAX_CALENDAR_YEAR) * 12 + 11;
        let clamped = total.clamp(min_total, max_total);
        let y = (clamped / 12) as u16;
        let m = ((clamped % 12) + 1) as u8;
        Self::new(y, m, self.day)
    }

    /// Formats this date as ISO `YYYY-MM-DD`.
    #[must_use]
    pub fn format_iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// Keyboard-accessible Gregorian month calendar grid (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalendarGridModel {
    widget_id: u64,
    label: String,
    selected: CalendarDate,
    focused_date: CalendarDate,
    min_date: Option<CalendarDate>,
    max_date: Option<CalendarDate>,
    disabled: bool,
    focused: bool,
}

impl CalendarGridModel {
    /// Creates a [`CalendarGridModel`] initialized to `initial`.
    #[must_use]
    pub fn new(widget_id: u64, label: impl Into<String>, initial: CalendarDate) -> Self {
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_CALENDAR_LABEL_BYTES),
            selected: initial,
            focused_date: initial,
            min_date: None,
            max_date: None,
            disabled: false,
            focused: false,
        }
    }

    /// Sets inclusive date bounds, normalizing inverted `(min, max)` fail-closed.
    #[must_use]
    pub fn with_bounds(
        mut self,
        min_date: Option<CalendarDate>,
        max_date: Option<CalendarDate>,
    ) -> Self {
        let (lo, hi) = match (min_date, max_date) {
            (Some(a), Some(b)) if a > b => (Some(b), Some(a)),
            pair => pair,
        };
        self.min_date = lo;
        self.max_date = hi;
        self.selected = self.clamp_date(self.selected);
        self.focused_date = self.clamp_date(self.focused_date);
        self
    }

    /// Disables date navigation and selection when `true`.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Updates keyboard focus state.
    pub const fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    fn clamp_date(&self, date: CalendarDate) -> CalendarDate {
        let mut d = date;
        if let Some(lo) = self.min_date
            && d < lo
        {
            d = lo;
        }
        if let Some(hi) = self.max_date
            && d > hi
        {
            d = hi;
        }
        d
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> u64 {
        self.widget_id
    }

    /// Borrows the sanitized calendar label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Returns the selected date.
    #[must_use]
    pub const fn selected(&self) -> CalendarDate {
        self.selected
    }

    /// Returns the focused cursor date.
    #[must_use]
    pub const fn focused_date(&self) -> CalendarDate {
        self.focused_date
    }

    /// Returns the displayed year.
    #[must_use]
    pub const fn view_year(&self) -> u16 {
        self.focused_date.year
    }

    /// Returns the displayed month (`1..=12`).
    #[must_use]
    pub const fn view_month(&self) -> u8 {
        self.focused_date.month
    }

    /// Returns the optional inclusive minimum date.
    #[must_use]
    pub const fn min_date(&self) -> Option<CalendarDate> {
        self.min_date
    }

    /// Returns the optional inclusive maximum date.
    #[must_use]
    pub const fn max_date(&self) -> Option<CalendarDate> {
        self.max_date
    }

    /// Reports whether editing is disabled.
    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Reports whether this calendar holds focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Reports whether `date` lies within `[min_date, max_date]`.
    #[must_use]
    pub fn is_in_range(&self, date: CalendarDate) -> bool {
        if let Some(lo) = self.min_date
            && date < lo
        {
            return false;
        }
        if let Some(hi) = self.max_date
            && date > hi
        {
            return false;
        }
        true
    }

    /// Selects `date` if enabled and within configured bounds.
    pub fn select_date(&mut self, date: CalendarDate) -> bool {
        if self.disabled || !self.is_in_range(date) {
            return false;
        }
        self.selected = date;
        self.focused_date = date;
        true
    }

    /// Moves the focused date by `delta` days, clamped to configured bounds.
    pub fn move_days(&mut self, delta: i32) -> bool {
        if self.disabled {
            return false;
        }
        let next = self.clamp_date(self.focused_date.add_days(delta));
        if next == self.focused_date {
            return false;
        }
        self.focused_date = next;
        true
    }

    /// Moves the focused date by `delta` months, clamped to configured bounds.
    pub fn move_months(&mut self, delta: i32) -> bool {
        if self.disabled {
            return false;
        }
        let next = self.clamp_date(self.focused_date.add_months(delta));
        if next == self.focused_date {
            return false;
        }
        self.focused_date = next;
        true
    }

    /// Commits the currently focused date as the selected date.
    pub fn commit_focused(&mut self) -> bool {
        if self.disabled || !self.is_in_range(self.focused_date) {
            return false;
        }
        self.selected = self.focused_date;
        true
    }
}
