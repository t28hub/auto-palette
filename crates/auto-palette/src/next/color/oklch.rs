use std::fmt;

use super::{Color, Oklab};
use crate::next::math::round;

/// A color in OKLCh, OKLab as lightness, chroma, and hue.
///
/// See [`Color`] for an example.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[non_exhaustive]
pub struct Oklch {
    /// The perceived lightness, 0.0 for black and 1.0 for white.
    pub l: f64,
    /// The chroma, how vivid the color is: 0.0 for a gray and up to about 0.32 for sRGB colors.
    pub c: f64,
    /// The hue in degrees, from 0.0 up to but not including 360.0, and 0.0 for a gray.
    pub h: f64,
}

impl Oklch {
    /// Creates a color in OKLCh from its lightness, chroma, and hue.
    ///
    /// # Arguments
    /// * `l` - The lightness.
    /// * `c` - The chroma.
    /// * `h` - The hue in degrees.
    ///
    /// # Returns
    /// An OKLCh color with the given `l`, `c`, and `h` values.
    #[inline]
    pub(crate) const fn new(l: f64, c: f64, h: f64) -> Self {
        Self { l, c, h }
    }
}

/// Formats the color as `oklch()` in CSS, with up to 5 decimal places, or 2 for the hue.
impl fmt::Display for Oklch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let l = round(self.l, 5);
        let c = round(self.c, 5);
        // Rounding can bring a hue up to 360.0.
        let h = round(self.h, 2) % 360.0;
        write!(f, "oklch({l} {c} {h})")
    }
}

/// Converts the a and b axes to chroma and hue.
impl From<Oklab> for Oklch {
    #[inline]
    fn from(Oklab { l, a, b }: Oklab) -> Self {
        let c = a.hypot(b);
        // Rounding can wrap a tiny negative angle to 360.0.
        let degrees = b.atan2(a).to_degrees().rem_euclid(360.0);
        let h = if degrees < 360.0 { degrees } else { 0.0 };
        Self::new(l, c, h)
    }
}

/// Same as [`Color::to_oklch`].
impl From<Color> for Oklch {
    #[inline]
    fn from(color: Color) -> Self {
        color.to_oklch()
    }
}

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;
    use rstest::rstest;
    #[cfg(feature = "serde")]
    use serde_test::{Token, assert_ser_tokens};

    use super::*;
    use crate::next::testing::color::color;

    #[rstest]
    #[case::without_trailing_zeros(Oklch::new(0.5643, 0.09, 123.4), "oklch(0.5643 0.09 123.4)")]
    #[case::without_decimal_points(Oklch::new(1.0, 0.0, 0.0), "oklch(1 0 0)")]
    #[case::rounded(
        Oklch::new(0.627_955_4, 0.257_683_3, 29.233_834),
        "oklch(0.62796 0.25768 29.23)"
    )]
    #[case::hue_rounded_to_full_turn(Oklch::new(0.5, 0.1, 359.996), "oklch(0.5 0.1 0)")]
    fn test_display(#[case] oklch: Oklch, #[case] expected: &str) {
        // Act
        let actual = oklch.to_string();

        // Assert
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case::red(
        Oklab::new(0.627_955, 0.224_863, 0.125_846),
        Oklch::new(0.627_955, 0.257_683, 29.233_834)
    )]
    #[case::blue(Oklab::new(0.452_014, -0.032_457, -0.311_528), Oklch::new(0.452_014, 0.313_214, 264.052_015))]
    fn test_from_oklab(#[case] oklab: Oklab, #[case] expected: Oklch) {
        // Act
        let actual = Oklch::from(oklab);

        // Assert
        assert_abs_diff_eq!(actual.l, expected.l, epsilon = 1e-6);
        assert_abs_diff_eq!(actual.c, expected.c, epsilon = 1e-6);
        assert_abs_diff_eq!(actual.h, expected.h, epsilon = 1e-6);
    }

    #[test]
    fn test_from_oklab_wraps_tiny_negative_angle() {
        // Arrange
        let oklab = Oklab::new(0.5, 0.1, -1e-18);

        // Act
        let actual = Oklch::from(oklab);

        // Assert
        assert_eq!(actual.h, 0.0);
    }

    #[test]
    fn test_from_oklab_gray() {
        // Arrange
        let oklab = Oklab::new(0.5, 0.0, 0.0);

        // Act
        let actual = Oklch::from(oklab);

        // Assert
        assert_eq!(actual, Oklch::new(0.5, 0.0, 0.0));
    }

    #[test]
    fn test_from_color() {
        // Arrange
        let color = color(0.6, 0.2, 0.1);

        // Act
        let actual = Oklch::from(color);

        // Assert
        assert_eq!(actual, color.to_oklch());
    }

    #[test]
    #[cfg(feature = "serde")]
    fn test_serialize() {
        // Arrange
        let oklch = Oklch::new(0.5, 0.1, 120.0);

        // Assert
        assert_ser_tokens(
            &oklch,
            &[
                Token::Struct {
                    name: "Oklch",
                    len: 3,
                },
                Token::Str("l"),
                Token::F64(0.5),
                Token::Str("c"),
                Token::F64(0.1),
                Token::Str("h"),
                Token::F64(120.0),
                Token::StructEnd,
            ],
        );
    }
}
