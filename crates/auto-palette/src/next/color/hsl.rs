use std::fmt;

use super::{Hue, Rgb, rgb::MAX_CHANNEL};
use crate::next::math::round;

/// A color in HSL, sRGB as hue, saturation, and lightness.
///
/// See [`Color`](super::Color) for an example.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[non_exhaustive]
pub struct Hsl {
    /// The hue, at 0.0 degrees for a gray.
    pub h: Hue,
    /// The saturation, from 0.0 for a gray to 1.0.
    pub s: f64,
    /// The lightness, from 0.0 for black to 1.0 for white.
    pub l: f64,
}

impl Hsl {
    /// Creates a color in HSL from its hue, saturation, and lightness.
    ///
    /// # Arguments
    /// * `h` - The hue.
    /// * `s` - The saturation.
    /// * `l` - The lightness.
    ///
    /// # Returns
    /// An HSL color with the given `h`, `s`, and `l` values.
    #[inline]
    pub(crate) const fn new(h: Hue, s: f64, l: f64) -> Self {
        Self { h, s, l }
    }
}

/// Formats the color as `hsl()` in CSS, with up to 2 decimal places.
impl fmt::Display for Hsl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = round(self.s * 100.0, 2);
        let l = round(self.l * 100.0, 2);
        write!(f, "hsl({} {s}% {l}%)", self.h)
    }
}

/// Converts with the formula of [CSS Color 4](https://www.w3.org/TR/css-color-4/#rgb-to-hsl).
impl From<Rgb> for Hsl {
    fn from(rgb: Rgb) -> Self {
        /// The sum of the largest and smallest channels of white.
        const MAX_SUM: f64 = 2.0 * MAX_CHANNEL;

        let Rgb { r, g, b } = rgb;
        let max = f64::from(r.max(g).max(b));
        let min = f64::from(r.min(g).min(b));
        let sum = max + min;
        let chroma = max - min;

        let s = if chroma == 0.0 {
            0.0
        } else {
            chroma / sum.min(MAX_SUM - sum)
        };
        Self::new(Hue::from_rgb(rgb), s, sum / MAX_SUM)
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
        Hsl::new(Hue::from_degrees(120.0), 0.75, 0.25),
        "hsl(120 75% 25%)"
    )]
    #[case::rounded(
        Hsl::new(Hue::from_degrees(214.010_695), 0.795_745, 0.539_216),
        "hsl(214.01 79.57% 53.92%)"
    )]
    fn test_display(#[case] hsl: Hsl, #[case] expected: &str) {
        // Act
        let actual = hsl.to_string();

        // Assert
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case::black(Rgb::new(0, 0, 0), 0.0, 0.0, 0.0)]
    #[case::gray(Rgb::new(128, 128, 128), 0.0, 0.0, 0.501_961)]
    #[case::white(Rgb::new(255, 255, 255), 0.0, 0.0, 1.0)]
    #[case::red(Rgb::new(255, 0, 0), 0.0, 1.0, 0.5)]
    #[case::yellow(Rgb::new(255, 255, 0), 60.0, 1.0, 0.5)]
    #[case::lime(Rgb::new(0, 255, 0), 120.0, 1.0, 0.5)]
    #[case::cyan(Rgb::new(0, 255, 255), 180.0, 1.0, 0.5)]
    #[case::blue(Rgb::new(0, 0, 255), 240.0, 1.0, 0.5)]
    #[case::magenta(Rgb::new(255, 0, 255), 300.0, 1.0, 0.5)]
    #[case::hotpink(Rgb::new(255, 105, 180), 330.0, 1.0, 0.705_882)]
    #[case::goldenrod(Rgb::new(218, 165, 32), 42.903_226, 0.744, 0.490_196)]
    #[case::mediumseagreen(Rgb::new(60, 179, 113), 146.722_689, 0.497_908, 0.468_627)]
    #[case::blueviolet(Rgb::new(138, 43, 226), 271.147_541, 0.759_336, 0.527_451)]
    fn test_from_rgb(#[case] rgb: Rgb, #[case] h: f64, #[case] s: f64, #[case] l: f64) {
        // Act
        let actual = Hsl::from(rgb);

        // Assert
        assert_abs_diff_eq!(actual.h.to_degrees(), h, epsilon = 1e-6);
        assert_abs_diff_eq!(actual.s, s, epsilon = 1e-6);
        assert_abs_diff_eq!(actual.l, l, epsilon = 1e-6);
    }

    #[test]
    #[cfg(feature = "serde")]
    fn test_serialize() {
        // Arrange
        let hsl = Hsl::new(Hue::from_degrees(120.0), 0.75, 0.25);

        // Assert
        assert_ser_tokens(
            &hsl,
            &[
                Token::Struct {
                    name: "Hsl",
                    len: 3,
                },
                Token::Str("h"),
                Token::F64(120.0),
                Token::Str("s"),
                Token::F64(0.75),
                Token::Str("l"),
                Token::F64(0.25),
                Token::StructEnd,
            ],
        );
    }
}
