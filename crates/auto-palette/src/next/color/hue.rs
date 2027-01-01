use std::fmt;

use super::Rgb;
use crate::next::math::round;

/// The degrees of a full turn.
const FULL_TURN: f64 = 360.0;

/// A hue, an angle from 0.0 up to but not including 360.0 degrees.
///
/// See [`Color`](super::Color) for an example.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize), serde(transparent))]
pub struct Hue(
    /// The angle in degrees.
    f64,
);

impl Hue {
    /// Creates a hue from an angle of any size.
    ///
    /// # Arguments
    /// * `degrees` - The angle in degrees.
    ///
    /// # Returns
    /// The hue at the same angle within one turn.
    #[inline]
    pub(crate) const fn from_degrees(degrees: f64) -> Self {
        let remainder = degrees % FULL_TURN;
        let wrapped = if remainder < 0.0 {
            remainder + FULL_TURN
        } else {
            remainder
        };
        // Rounding can bring a tiny negative angle up to a full turn.
        Self(if wrapped < FULL_TURN { wrapped } else { 0.0 })
    }

    /// Creates the hue of a color on the RGB color wheel, which differs from its hue in OKLCh.
    ///
    /// Uses the formula of [CSS Color 4](https://www.w3.org/TR/css-color-4/#rgb-to-hsl).
    ///
    /// # Arguments
    /// * `rgb` - The color in sRGB.
    ///
    /// # Returns
    /// The hue of `rgb`, at 0.0 degrees for a gray.
    pub(crate) fn from_rgb(Rgb { r, g, b }: Rgb) -> Self {
        let r = f64::from(r);
        let g = f64::from(g);
        let b = f64::from(b);

        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let chroma = max - min;
        if chroma == 0.0 {
            return Self::from_degrees(0.0);
        }

        let sector = if max == r {
            (g - b) / chroma
        } else if max == g {
            (b - r) / chroma + 2.0
        } else {
            (r - g) / chroma + 4.0
        };
        Self::from_degrees(sector * 60.0)
    }

    /// Converts the hue to degrees.
    ///
    /// # Returns
    /// The angle in degrees.
    #[inline]
    #[must_use]
    pub const fn to_degrees(self) -> f64 {
        self.0
    }

    /// Converts the hue to radians.
    ///
    /// # Returns
    /// The angle in radians.
    #[inline]
    pub(crate) const fn to_radians(self) -> f64 {
        self.0.to_radians()
    }
}

/// Formats the hue in degrees without a unit, with up to 2 decimal places.
impl fmt::Display for Hue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Rounding can bring a hue up to a full turn.
        write!(f, "{}", round(self.0, 2) % FULL_TURN)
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
    #[case::zero(0.0, 0.0)]
    #[case::within_turn(214.5, 214.5)]
    #[case::full_turn(360.0, 0.0)]
    #[case::above_full_turn(450.0, 90.0)]
    #[case::negative(-90.0, 270.0)]
    #[case::tiny_negative(-1e-18, 0.0)]
    fn test_from_degrees(#[case] degrees: f64, #[case] expected: f64) {
        // Act
        let actual = Hue::from_degrees(degrees);

        // Assert
        assert_eq!(actual.to_degrees(), expected);
    }

    #[rstest]
    #[case::without_decimal_points(120.0, "120")]
    #[case::rounded(214.010_695, "214.01")]
    #[case::rounded_to_full_turn(359.996, "0")]
    fn test_display(#[case] degrees: f64, #[case] expected: &str) {
        // Arrange
        let hue = Hue::from_degrees(degrees);

        // Act
        let actual = hue.to_string();

        // Assert
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case::black(Rgb::new(0, 0, 0), 0.0)]
    #[case::gray(Rgb::new(128, 128, 128), 0.0)]
    #[case::white(Rgb::new(255, 255, 255), 0.0)]
    #[case::red(Rgb::new(255, 0, 0), 0.0)]
    #[case::yellow(Rgb::new(255, 255, 0), 60.0)]
    #[case::lime(Rgb::new(0, 255, 0), 120.0)]
    #[case::cyan(Rgb::new(0, 255, 255), 180.0)]
    #[case::blue(Rgb::new(0, 0, 255), 240.0)]
    #[case::magenta(Rgb::new(255, 0, 255), 300.0)]
    #[case::hotpink(Rgb::new(255, 105, 180), 330.0)]
    fn test_from_rgb(#[case] rgb: Rgb, #[case] expected: f64) {
        // Act
        let actual = Hue::from_rgb(rgb);

        // Assert
        assert_abs_diff_eq!(actual.to_degrees(), expected, epsilon = 1e-6);
    }

    #[test]
    #[cfg(feature = "serde")]
    fn test_serialize() {
        // Arrange
        let hue = Hue::from_degrees(120.0);

        // Assert
        assert_ser_tokens(&hue, &[Token::F64(120.0)]);
    }
}
