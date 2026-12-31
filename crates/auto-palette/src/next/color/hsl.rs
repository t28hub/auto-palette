use std::fmt;

use super::Rgb;
use crate::next::math::round;

/// A color in HSL, sRGB as hue, saturation, and lightness.
///
/// See [`Color`](super::Color) for an example.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[non_exhaustive]
pub struct Hsl {
    /// The hue in degrees, from 0.0 up to but not including 360.0, and 0.0 for a gray.
    pub h: f64,
    /// The saturation, from 0.0 for a gray to 1.0.
    pub s: f64,
    /// The lightness, from 0.0 for black to 1.0 for white.
    pub l: f64,
}

impl Hsl {
    /// Creates a color in HSL from its hue, saturation, and lightness.
    ///
    /// # Arguments
    /// * `h` - The hue in degrees.
    /// * `s` - The saturation.
    /// * `l` - The lightness.
    ///
    /// # Returns
    /// An HSL color with the given `h`, `s`, and `l` values.
    #[inline]
    pub(crate) const fn new(h: f64, s: f64, l: f64) -> Self {
        Self { h, s, l }
    }
}

/// Formats the color as `hsl()` in CSS, with up to 2 decimal places.
impl fmt::Display for Hsl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Rounding can bring a hue up to 360.0.
        let h = round(self.h, 2) % 360.0;
        let s = round(self.s * 100.0, 2);
        let l = round(self.l * 100.0, 2);
        write!(f, "hsl({h} {s}% {l}%)")
    }
}

/// Converts with the formula of [CSS Color 4](https://www.w3.org/TR/css-color-4/#rgb-to-hsl).
impl From<Rgb> for Hsl {
    fn from(Rgb { r, g, b }: Rgb) -> Self {
        /// The sum of the largest and smallest channels of white.
        const MAX_SUM: f64 = 510.0;

        let r = f64::from(r);
        let g = f64::from(g);
        let b = f64::from(b);

        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let sum = max + min;
        let chroma = max - min;

        let l = sum / MAX_SUM;
        if chroma == 0.0 {
            return Self::new(0.0, 0.0, l);
        }

        let s = chroma / sum.min(MAX_SUM - sum);
        let sector = if max == r {
            (g - b) / chroma
        } else if max == g {
            (b - r) / chroma + 2.0
        } else {
            (r - g) / chroma + 4.0
        };
        let h = (sector * 60.0).rem_euclid(360.0);
        Self::new(h, s, l)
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
    #[case::without_decimal_points(Hsl::new(120.0, 0.75, 0.25), "hsl(120 75% 25%)")]
    #[case::rounded(
        Hsl::new(214.010_695, 0.795_745, 0.539_216),
        "hsl(214.01 79.57% 53.92%)"
    )]
    #[case::hue_rounded_to_full_turn(Hsl::new(359.996, 0.75, 0.25), "hsl(0 75% 25%)")]
    fn test_display(#[case] hsl: Hsl, #[case] expected: &str) {
        // Act
        let actual = hsl.to_string();

        // Assert
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case::black(Rgb::new(0, 0, 0), Hsl::new(0.0, 0.0, 0.0))]
    #[case::gray(Rgb::new(128, 128, 128), Hsl::new(0.0, 0.0, 0.501_961))]
    #[case::white(Rgb::new(255, 255, 255), Hsl::new(0.0, 0.0, 1.0))]
    #[case::red(Rgb::new(255, 0, 0), Hsl::new(0.0, 1.0, 0.5))]
    #[case::yellow(Rgb::new(255, 255, 0), Hsl::new(60.0, 1.0, 0.5))]
    #[case::lime(Rgb::new(0, 255, 0), Hsl::new(120.0, 1.0, 0.5))]
    #[case::cyan(Rgb::new(0, 255, 255), Hsl::new(180.0, 1.0, 0.5))]
    #[case::blue(Rgb::new(0, 0, 255), Hsl::new(240.0, 1.0, 0.5))]
    #[case::magenta(Rgb::new(255, 0, 255), Hsl::new(300.0, 1.0, 0.5))]
    #[case::hotpink(Rgb::new(255, 105, 180), Hsl::new(330.0, 1.0, 0.705_882))]
    #[case::goldenrod(Rgb::new(218, 165, 32), Hsl::new(42.903_226, 0.744, 0.490_196))]
    #[case::mediumseagreen(Rgb::new(60, 179, 113), Hsl::new(146.722_689, 0.497_908, 0.468_627))]
    #[case::blueviolet(Rgb::new(138, 43, 226), Hsl::new(271.147_541, 0.759_336, 0.527_451))]
    fn test_from_rgb(#[case] rgb: Rgb, #[case] expected: Hsl) {
        // Act
        let actual = Hsl::from(rgb);

        // Assert
        assert_abs_diff_eq!(actual.h, expected.h, epsilon = 1e-6);
        assert_abs_diff_eq!(actual.s, expected.s, epsilon = 1e-6);
        assert_abs_diff_eq!(actual.l, expected.l, epsilon = 1e-6);
    }

    #[test]
    #[cfg(feature = "serde")]
    fn test_serialize() {
        // Arrange
        let hsl = Hsl::new(120.0, 0.75, 0.25);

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
