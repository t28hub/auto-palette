use std::fmt;

use super::{Hue, Rgb, rgb::MAX_CHANNEL};
use crate::next::math::round;

/// A color in HSV, sRGB as hue, saturation, and value.
///
/// See [`Color`](super::Color) for an example.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[non_exhaustive]
pub struct Hsv {
    /// The hue, at 0.0 degrees for a gray.
    pub h: Hue,
    /// The saturation, from 0.0 for a gray to 1.0.
    pub s: f64,
    /// The value, from 0.0 for black to 1.0.
    pub v: f64,
}

impl Hsv {
    /// Creates a color in HSV from its hue, saturation, and value.
    ///
    /// # Arguments
    /// * `h` - The hue.
    /// * `s` - The saturation.
    /// * `v` - The value.
    ///
    /// # Returns
    /// An HSV color with the given `h`, `s`, and `v` values.
    #[inline]
    pub(crate) const fn new(h: Hue, s: f64, v: f64) -> Self {
        Self { h, s, v }
    }
}

/// Formats the color like `hsl()` in CSS, which has no `hsv()`, with up to 2 decimal places.
impl fmt::Display for Hsv {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = round(self.s * 100.0, 2);
        let v = round(self.v * 100.0, 2);
        write!(f, "hsv({} {s}% {v}%)", self.h)
    }
}

/// Converts with the formula of [HSV](https://en.wikipedia.org/wiki/HSL_and_HSV#From_RGB).
impl From<Rgb> for Hsv {
    fn from(rgb: Rgb) -> Self {
        let Rgb { r, g, b } = rgb;
        let max = f64::from(r.max(g).max(b));
        let min = f64::from(r.min(g).min(b));

        let s = if max == 0.0 { 0.0 } else { (max - min) / max };
        Self::new(Hue::from_rgb(rgb), s, max / MAX_CHANNEL)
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
        Hsv::new(Hue::from_degrees(120.0), 0.75, 0.25),
        "hsv(120 75% 25%)"
    )]
    #[case::rounded(
        Hsv::new(Hue::from_degrees(214.010_695), 0.806_034, 0.909_804),
        "hsv(214.01 80.6% 90.98%)"
    )]
    fn test_display(#[case] hsv: Hsv, #[case] expected: &str) {
        // Act
        let actual = hsv.to_string();

        // Assert
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case::black(Rgb::new(0, 0, 0), 0.0, 0.0, 0.0)]
    #[case::gray(Rgb::new(128, 128, 128), 0.0, 0.0, 0.501_961)]
    #[case::white(Rgb::new(255, 255, 255), 0.0, 0.0, 1.0)]
    #[case::red(Rgb::new(255, 0, 0), 0.0, 1.0, 1.0)]
    #[case::yellow(Rgb::new(255, 255, 0), 60.0, 1.0, 1.0)]
    #[case::lime(Rgb::new(0, 255, 0), 120.0, 1.0, 1.0)]
    #[case::cyan(Rgb::new(0, 255, 255), 180.0, 1.0, 1.0)]
    #[case::blue(Rgb::new(0, 0, 255), 240.0, 1.0, 1.0)]
    #[case::magenta(Rgb::new(255, 0, 255), 300.0, 1.0, 1.0)]
    #[case::hotpink(Rgb::new(255, 105, 180), 330.0, 0.588_235, 1.0)]
    #[case::goldenrod(Rgb::new(218, 165, 32), 42.903_226, 0.853_211, 0.854_902)]
    #[case::mediumseagreen(Rgb::new(60, 179, 113), 146.722_689, 0.664_804, 0.701_961)]
    #[case::blueviolet(Rgb::new(138, 43, 226), 271.147_541, 0.809_735, 0.886_275)]
    fn test_from_rgb(#[case] rgb: Rgb, #[case] h: f64, #[case] s: f64, #[case] v: f64) {
        // Act
        let actual = Hsv::from(rgb);

        // Assert
        assert_abs_diff_eq!(actual.h.to_degrees(), h, epsilon = 1e-6);
        assert_abs_diff_eq!(actual.s, s, epsilon = 1e-6);
        assert_abs_diff_eq!(actual.v, v, epsilon = 1e-6);
    }

    #[test]
    #[cfg(feature = "serde")]
    fn test_serialize() {
        // Arrange
        let hsv = Hsv::new(Hue::from_degrees(120.0), 0.75, 0.25);

        // Assert
        assert_ser_tokens(
            &hsv,
            &[
                Token::Struct {
                    name: "Hsv",
                    len: 3,
                },
                Token::Str("h"),
                Token::F64(120.0),
                Token::Str("s"),
                Token::F64(0.75),
                Token::Str("v"),
                Token::F64(0.25),
                Token::StructEnd,
            ],
        );
    }
}
