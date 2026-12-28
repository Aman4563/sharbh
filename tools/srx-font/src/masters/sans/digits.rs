//! Tabular lining figures `'0'..='9'` (`adv = 1080`) for Proportional UI-Sans.

use super::SansMetrics;
use crate::masters::{MasterGlyph, digits};

/// Uniform tabular advance width for UI-Sans digits `'0'..='9'`.
pub const SANS_DIGIT_ADVANCE: u16 = 1080;

/// Builds the point-compatible tabular lining digit master for `'0'..='9'` at `adv = 1080`.
#[must_use]
pub fn build_digit(ch: char, m: SansMetrics) -> MasterGlyph {
    let frame = m.as_frame(f64::from(SANS_DIGIT_ADVANCE));
    let mut g = digits::build_digit(ch, frame);
    // Optically center '1' with a crisp grotesque flag and balanced LSB/RSB.
    if ch == '1' {
        let cx = f64::from(SANS_DIGIT_ADVANCE) * 0.5;
        let sx0 = cx - m.v * 0.22;
        let sx1 = sx0 + m.v;
        let flag_x = (sx0 - 210.0).max(200.0);
        let cap = m.cap;
        let sf = m.h * 0.94;
        g.contours = vec![crate::masters::geom::poly_contour(
            &[
                (sx0, 0.0),
                (sx0, cap - sf - 140.0),
                (flag_x, cap - sf - 220.0),
                (flag_x, cap - 168.0),
                (sx0 + 10.0, cap),
                (sx1, cap),
                (sx1, 0.0),
            ],
            true,
        )];
    }
    g
}
