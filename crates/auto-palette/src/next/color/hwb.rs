use std::fmt;

use super::{Hue, Rgb, rgb::MAX_CHANNEL};
use crate::next::math::round;

/// A color in HWB, sRGB as hue, whiteness, and blackness.
///
/// See [`Color`](super::Color) for an example.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[non_exhaustive]
pub struct Hwb {
    /// The hue, at 0.0 degrees for a gray.
    pub h: Hue,
    /// The whiteness, from 0.0 to 1.0 for white.
    pub w: f64,
    /// The blackness, from 0.0 to 1.0 for black.
    pub b: f64,
}

impl Hwb {
    /// Creates a color in HWB from its hue, whiteness, and blackness.
    ///
    /// # Arguments
    /// * `h` - The hue.
    /// * `w` - The whiteness.
    /// * `b` - The blackness.
    ///
    /// # Returns
    /// An HWB color with the given `h`, `w`, and `b` values.
    #[inline]
    pub(crate) const fn new(h: Hue, w: f64, b: f64) -> Self {
        Self { h, w, b }
    }
}

/// Formats the color as `hwb()` in CSS, with up to 2 decimal places.
impl fmt::Display for Hwb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let w = round(self.w * 100.0, 2);
        let b = round(self.b * 100.0, 2);
        write!(f, "hwb({} {w}% {b}%)", self.h)
    }
}

/// Converts with the formula of [CSS Color 4](https://www.w3.org/TR/css-color-4/#rgb-to-hwb).
impl From<Rgb> for Hwb {
    fn from(rgb: Rgb) -> Self {
        let Rgb { r, g, b } = rgb;
        let max = f64::from(r.max(g).max(b));
        let min = f64::from(r.min(g).min(b));
        Self::new(
            Hue::from_rgb(rgb),
            min / MAX_CHANNEL,
            (MAX_CHANNEL - max) / MAX_CHANNEL,
        )
    }
}

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;
    use rstest::rstest;
    #[cfg(feature = "serde")]
    use serde_test::{Token, assert_ser_tokens};

    use super::*;

    #[rstest]
    #[case::without_decimal_points(
        Hwb::new(Hue::from_degrees(120.0), 0.25, 0.5),
        "hwb(120 25% 50%)"
    )]
    #[case::rounded(
        Hwb::new(Hue::from_degrees(214.010_695), 0.176_471, 0.090_196),
        "hwb(214.01 17.65% 9.02%)"
    )]
    fn test_display(#[case] hwb: Hwb, #[case] expected: &str) {
        // Act
        let actual = hwb.to_string();

        // Assert
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case::black(Rgb::new(0, 0, 0), 0.0, 0.0, 1.0)]
    #[case::gray(Rgb::new(128, 128, 128), 0.0, 0.501_961, 0.498_039)]
    #[case::white(Rgb::new(255, 255, 255), 0.0, 1.0, 0.0)]
    #[case::red(Rgb::new(255, 0, 0), 0.0, 0.0, 0.0)]
    #[case::yellow(Rgb::new(255, 255, 0), 60.0, 0.0, 0.0)]
    #[case::lime(Rgb::new(0, 255, 0), 120.0, 0.0, 0.0)]
    #[case::cyan(Rgb::new(0, 255, 255), 180.0, 0.0, 0.0)]
    #[case::blue(Rgb::new(0, 0, 255), 240.0, 0.0, 0.0)]
    #[case::magenta(Rgb::new(255, 0, 255), 300.0, 0.0, 0.0)]
    #[case::hotpink(Rgb::new(255, 105, 180), 330.0, 0.411_765, 0.0)]
    #[case::goldenrod(Rgb::new(218, 165, 32), 42.903_226, 0.125_490, 0.145_098)]
    #[case::mediumseagreen(Rgb::new(60, 179, 113), 146.722_689, 0.235_294, 0.298_039)]
    #[case::blueviolet(Rgb::new(138, 43, 226), 271.147_541, 0.168_627, 0.113_725)]
    fn test_from_rgb(#[case] rgb: Rgb, #[case] h: f64, #[case] w: f64, #[case] b: f64) {
        // Act
        let actual = Hwb::from(rgb);

        // Assert
        assert_abs_diff_eq!(actual.h.to_degrees(), h, epsilon = 1e-6);
        assert_abs_diff_eq!(actual.w, w, epsilon = 1e-6);
        assert_abs_diff_eq!(actual.b, b, epsilon = 1e-6);
    }

    #[test]
    #[cfg(feature = "serde")]
    fn test_serialize() {
        // Arrange
        let hwb = Hwb::new(Hue::from_degrees(120.0), 0.25, 0.5);

        // Assert
        assert_ser_tokens(
            &hwb,
            &[
                Token::Struct {
                    name: "Hwb",
                    len: 3,
                },
                Token::Str("h"),
                Token::F64(120.0),
                Token::Str("w"),
                Token::F64(0.25),
                Token::Str("b"),
                Token::F64(0.5),
                Token::StructEnd,
            ],
        );
    }
}
