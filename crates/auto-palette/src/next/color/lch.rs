use std::fmt;

use super::{Hue, Lab};
use crate::next::math::round;

/// A color in CIELCh, CIELAB as lightness, chroma, and hue.
///
/// Uses the D50 white point, as [`Lab`] does.
///
/// See [`Color`](super::Color) for an example.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[non_exhaustive]
pub struct Lch {
    /// The perceived lightness, 0.0 for black and 100.0 for white.
    pub l: f64,
    /// The chroma, how vivid the color is: 0.0 for a gray and up to about 131 for sRGB colors.
    pub c: f64,
    /// The hue, at 0.0 degrees for a gray.
    pub h: Hue,
}

impl Lch {
    /// Creates a color in CIELCh from its lightness, chroma, and hue.
    ///
    /// # Arguments
    /// * `l` - The lightness.
    /// * `c` - The chroma.
    /// * `h` - The hue.
    ///
    /// # Returns
    /// A CIELCh color with the given `l`, `c`, and `h` values.
    #[inline]
    pub(crate) const fn new(l: f64, c: f64, h: Hue) -> Self {
        Self { l, c, h }
    }
}

/// Formats the color as `lch()` in CSS, with up to 2 decimal places.
impl fmt::Display for Lch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let l = round(self.l, 2);
        let c = round(self.c, 2);
        write!(f, "lch({l} {c} {})", self.h)
    }
}

/// Converts the a and b axes to chroma and hue.
impl From<Lab> for Lch {
    #[inline]
    fn from(Lab { l, a, b }: Lab) -> Self {
        let c = a.hypot(b);
        let h = Hue::from_degrees(b.atan2(a).to_degrees());
        Self::new(l, c, h)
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
    #[case::without_trailing_zeros(
        Lch::new(54.5, 10.25, Hue::from_degrees(123.4)),
        "lch(54.5 10.25 123.4)"
    )]
    #[case::without_decimal_points(Lch::new(100.0, 0.0, Hue::from_degrees(0.0)), "lch(100 0 0)")]
    #[case::rounded(
        Lch::new(54.290_541, 106.837_182, Hue::from_degrees(40.857_657)),
        "lch(54.29 106.84 40.86)"
    )]
    fn test_display(#[case] lch: Lch, #[case] expected: &str) {
        // Act
        let actual = lch.to_string();

        // Assert
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case::red(
        Lab::new(54.290_541, 80.804_928, 69.890_965),
        54.290_541,
        106.837_182,
        40.857_657
    )]
    #[case::lime(
        Lab::new(87.818_534, -79.271_061, 80.994_581),
        87.818_534,
        113.331_475,
        134.383_856
    )]
    #[case::blue(
        Lab::new(29.568_302, 68.287_365, -112.029_710),
        29.568_302,
        131.201_448,
        301.364_268
    )]
    fn test_from_lab(#[case] lab: Lab, #[case] l: f64, #[case] c: f64, #[case] h: f64) {
        // Act
        let actual = Lch::from(lab);

        // Assert
        assert_abs_diff_eq!(actual.l, l, epsilon = 1e-5);
        assert_abs_diff_eq!(actual.c, c, epsilon = 1e-5);
        assert_abs_diff_eq!(actual.h.to_degrees(), h, epsilon = 1e-5);
    }

    #[test]
    fn test_from_lab_gray() {
        // Arrange
        let lab = Lab::new(50.0, 0.0, 0.0);

        // Act
        let actual = Lch::from(lab);

        // Assert
        assert_eq!(actual, Lch::new(50.0, 0.0, Hue::from_degrees(0.0)));
    }

    #[test]
    #[cfg(feature = "serde")]
    fn test_serialize() {
        // Arrange
        let lch = Lch::new(50.0, 10.0, Hue::from_degrees(120.0));

        // Assert
        assert_ser_tokens(
            &lch,
            &[
                Token::Struct {
                    name: "Lch",
                    len: 3,
                },
                Token::Str("l"),
                Token::F64(50.0),
                Token::Str("c"),
                Token::F64(10.0),
                Token::Str("h"),
                Token::F64(120.0),
                Token::StructEnd,
            ],
        );
    }
}
