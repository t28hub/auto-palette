use std::fmt;

use super::{Rgb, rgb::MAX_CHANNEL};
use crate::next::math::round;

/// A color in CMYK, sRGB as cyan, magenta, yellow, and black.
///
/// The values come from a simple calculation without an ICC profile, so do not use them for print.
///
/// See [`Color`](super::Color) for an example.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[non_exhaustive]
pub struct Cmyk {
    /// The cyan, from 0.0 to 1.0, at 0.0 for a gray.
    pub c: f64,
    /// The magenta, from 0.0 to 1.0, at 0.0 for a gray.
    pub m: f64,
    /// The yellow, from 0.0 to 1.0, at 0.0 for a gray.
    pub y: f64,
    /// The black, from 0.0 to 1.0 for black.
    pub k: f64,
}

impl Cmyk {
    /// Creates a color in CMYK from its cyan, magenta, yellow, and black.
    ///
    /// # Arguments
    /// * `c` - The cyan.
    /// * `m` - The magenta.
    /// * `y` - The yellow.
    /// * `k` - The black.
    ///
    /// # Returns
    /// A CMYK color with the given `c`, `m`, `y`, and `k` values.
    #[inline]
    pub(crate) const fn new(c: f64, m: f64, y: f64, k: f64) -> Self {
        Self { c, m, y, k }
    }
}

/// Formats the color as `cmyk()`, which is not in CSS, with up to 2 decimal places.
impl fmt::Display for Cmyk {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let c = round(self.c * 100.0, 2);
        let m = round(self.m * 100.0, 2);
        let y = round(self.y * 100.0, 2);
        let k = round(self.k * 100.0, 2);
        write!(f, "cmyk({c}% {m}% {y}% {k}%)")
    }
}

/// Converts with the simple formula of [CSS Color 5](https://www.w3.org/TR/css-color-5/#cmyk-rgb).
impl From<Rgb> for Cmyk {
    fn from(Rgb { r, g, b }: Rgb) -> Self {
        let max = r.max(g).max(b);
        if max == 0 {
            return Self::new(0.0, 0.0, 0.0, 1.0);
        }

        let max = f64::from(max);
        Self::new(
            (max - f64::from(r)) / max,
            (max - f64::from(g)) / max,
            (max - f64::from(b)) / max,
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
    #[case::without_decimal_points(Cmyk::new(0.0, 0.25, 0.5, 0.75), "cmyk(0% 25% 50% 75%)")]
    #[case::rounded(
        Cmyk::new(0.0, 0.243_119, 0.853_211, 0.145_098),
        "cmyk(0% 24.31% 85.32% 14.51%)"
    )]
    fn test_display(#[case] cmyk: Cmyk, #[case] expected: &str) {
        // Act
        let actual = cmyk.to_string();

        // Assert
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case::black(Rgb::new(0, 0, 0), 0.0, 0.0, 0.0, 1.0)]
    #[case::gray(Rgb::new(128, 128, 128), 0.0, 0.0, 0.0, 0.498_039)]
    #[case::white(Rgb::new(255, 255, 255), 0.0, 0.0, 0.0, 0.0)]
    #[case::red(Rgb::new(255, 0, 0), 0.0, 1.0, 1.0, 0.0)]
    #[case::yellow(Rgb::new(255, 255, 0), 0.0, 0.0, 1.0, 0.0)]
    #[case::lime(Rgb::new(0, 255, 0), 1.0, 0.0, 1.0, 0.0)]
    #[case::cyan(Rgb::new(0, 255, 255), 1.0, 0.0, 0.0, 0.0)]
    #[case::blue(Rgb::new(0, 0, 255), 1.0, 1.0, 0.0, 0.0)]
    #[case::magenta(Rgb::new(255, 0, 255), 0.0, 1.0, 0.0, 0.0)]
    #[case::hotpink(Rgb::new(255, 105, 180), 0.0, 0.588_235, 0.294_118, 0.0)]
    #[case::goldenrod(Rgb::new(218, 165, 32), 0.0, 0.243_119, 0.853_211, 0.145_098)]
    #[case::mediumseagreen(Rgb::new(60, 179, 113), 0.664_804, 0.0, 0.368_715, 0.298_039)]
    #[case::blueviolet(Rgb::new(138, 43, 226), 0.389_381, 0.809_735, 0.0, 0.113_725)]
    fn test_from_rgb(
        #[case] rgb: Rgb,
        #[case] c: f64,
        #[case] m: f64,
        #[case] y: f64,
        #[case] k: f64,
    ) {
        // Act
        let actual = Cmyk::from(rgb);

        // Assert
        assert_abs_diff_eq!(actual.c, c, epsilon = 1e-6);
        assert_abs_diff_eq!(actual.m, m, epsilon = 1e-6);
        assert_abs_diff_eq!(actual.y, y, epsilon = 1e-6);
        assert_abs_diff_eq!(actual.k, k, epsilon = 1e-6);
    }

    #[test]
    #[cfg(feature = "serde")]
    fn test_serialize() {
        // Arrange
        let cmyk = Cmyk::new(0.0, 0.25, 0.5, 0.75);

        // Assert
        assert_ser_tokens(
            &cmyk,
            &[
                Token::Struct {
                    name: "Cmyk",
                    len: 4,
                },
                Token::Str("c"),
                Token::F64(0.0),
                Token::Str("m"),
                Token::F64(0.25),
                Token::Str("y"),
                Token::F64(0.5),
                Token::Str("k"),
                Token::F64(0.75),
                Token::StructEnd,
            ],
        );
    }
}
