use std::fmt;

use super::{Color, LinearRgb, Oklch};
use crate::next::math::round;

/// A color in OKLab, a color space where equal distances look like equal differences.
///
/// See [`Color`] for an example.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[non_exhaustive]
pub struct Oklab {
    /// The perceived lightness, 0.0 for black and 1.0 for white.
    pub l: f64,
    /// The green (negative) to red (positive) axis, from about -0.4 to 0.4 for sRGB colors.
    pub a: f64,
    /// The blue (negative) to yellow (positive) axis, from about -0.4 to 0.4 for sRGB colors.
    pub b: f64,
}

impl Oklab {
    /// Creates a color in OKLab from its lightness and two color axes.
    ///
    /// # Arguments
    /// * `l` - The lightness.
    /// * `a` - The green-red value.
    /// * `b` - The blue-yellow value.
    ///
    /// # Returns
    /// An OKLab color with the given `l`, `a`, and `b` values.
    #[inline]
    pub(crate) const fn new(l: f64, a: f64, b: f64) -> Self {
        Self { l, a, b }
    }
}

/// Formats the color as `oklab()` in CSS, with up to 5 decimal places.
impl fmt::Display for Oklab {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let l = round(self.l, 5);
        let a = round(self.a, 5);
        let b = round(self.b, 5);
        write!(f, "oklab({l} {a} {b})")
    }
}

/// Converts through the cone responses L, M, and S, with the matrices of
/// [CSS Color 4](https://www.w3.org/TR/css-color-4/#color-conversion-code).
///
/// Each row works on offsets from one component, so its weights sum to exactly 1.0 or 0.0, and a
/// gray gets a and b of exactly 0.0.
impl From<LinearRgb> for Oklab {
    #[inline]
    fn from(LinearRgb { r, g, b }: LinearRgb) -> Self {
        // The product of `XYZtoLMS` and `lin_sRGB_to_XYZ`, without the weights of red.
        let g_offset = g - r;
        let b_offset = b - r;
        let l = r + 0.536_332_537_261_734_8 * g_offset + 0.051_445_993_267_502_2 * b_offset;
        let m = r + 0.680_699_550_645_234_4 * g_offset + 0.107_396_953_536_940_6 * b_offset;
        let s = r + 0.281_718_839_136_121_5 * g_offset + 0.629_978_701_673_822_2 * b_offset;
        let l = l.cbrt();
        let m = m.cbrt();
        let s = s.cbrt();

        // `LMStoOKLab`, without the weights of M.
        let l_offset = l - m;
        let s_offset = s - m;
        Self::new(
            m + 0.210_454_268_309_314 * l_offset - 0.004_072_043_011_619_3 * s_offset,
            1.977_998_532_431_168_4 * l_offset + 0.450_593_709_617_411 * s_offset,
            0.025_904_042_465_547_8 * l_offset - 0.808_675_754_923_077_4 * s_offset,
        )
    }
}

/// Converts chroma and hue back to the a and b axes.
impl From<Oklch> for Oklab {
    #[inline]
    fn from(Oklch { l, c, h }: Oklch) -> Self {
        let (sin, cos) = h.to_radians().sin_cos();
        Self::new(l, c * cos, c * sin)
    }
}

/// Same as [`Color::to_oklab`].
impl From<Color> for Oklab {
    #[inline]
    fn from(color: Color) -> Self {
        color.to_oklab()
    }
}

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;
    use rstest::rstest;
    #[cfg(feature = "serde")]
    use serde_test::{Token, assert_ser_tokens};

    use super::*;
    use crate::next::{color::Hue, testing::color::color};

    #[rstest]
    #[case::without_trailing_zeros(Oklab::new(0.54, -0.1, -0.02), "oklab(0.54 -0.1 -0.02)")]
    #[case::without_decimal_points(Oklab::new(1.0, 0.0, 0.0), "oklab(1 0 0)")]
    #[case::rounded(
        Oklab::new(0.627_955_4, 0.224_863_1, 0.125_846_3),
        "oklab(0.62796 0.22486 0.12585)"
    )]
    fn test_display(#[case] oklab: Oklab, #[case] expected: &str) {
        // Act
        let actual = oklab.to_string();

        // Assert
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case::black(LinearRgb::new(0.0, 0.0, 0.0), Oklab::new(0.0, 0.0, 0.0))]
    #[case::white(LinearRgb::new(1.0, 1.0, 1.0), Oklab::new(1.0, 0.0, 0.0))]
    #[case::red(
        LinearRgb::new(1.0, 0.0, 0.0),
        Oklab::new(0.627_955, 0.224_863, 0.125_846)
    )]
    #[case::green(LinearRgb::new(0.0, 1.0, 0.0), Oklab::new(0.866_440, -0.233_888, 0.179_498))]
    #[case::blue(LinearRgb::new(0.0, 0.0, 1.0), Oklab::new(0.452_014, -0.032_457, -0.311_528))]
    fn test_from_linear_rgb(#[case] rgb: LinearRgb, #[case] expected: Oklab) {
        // Act
        let actual = Oklab::from(rgb);

        // Assert
        assert_abs_diff_eq!(actual.l, expected.l, epsilon = 1e-5);
        assert_abs_diff_eq!(actual.a, expected.a, epsilon = 1e-5);
        assert_abs_diff_eq!(actual.b, expected.b, epsilon = 1e-5);
    }

    #[rstest]
    #[case::dark(0.001)]
    #[case::middle(0.215_860_500_2)]
    #[case::white(1.0)]
    fn test_from_linear_rgb_gray_without_chroma(#[case] value: f64) {
        // Arrange
        let rgb = LinearRgb::new(value, value, value);

        // Act
        let actual = Oklab::from(rgb);

        // Assert
        assert_eq!((actual.a, actual.b), (0.0, 0.0));
    }

    #[test]
    fn test_from_linear_rgb_white_lightness() {
        // Act
        let actual = Oklab::from(LinearRgb::new(1.0, 1.0, 1.0));

        // Assert
        assert_eq!(actual.l, 1.0);
    }

    #[test]
    fn test_from_oklch() {
        // Arrange
        let oklch = Oklch::new(0.627_955, 0.257_683, Hue::from_degrees(29.233_834));

        // Act
        let actual = Oklab::from(oklch);

        // Assert
        assert_abs_diff_eq!(actual.l, 0.627_955, epsilon = 1e-6);
        assert_abs_diff_eq!(actual.a, 0.224_863, epsilon = 1e-6);
        assert_abs_diff_eq!(actual.b, 0.125_846, epsilon = 1e-6);
    }

    #[test]
    fn test_from_color() {
        // Arrange
        let color = color(0.6, 0.2, 0.1);

        // Act
        let actual = Oklab::from(color);

        // Assert
        assert_eq!(actual, color.to_oklab());
    }

    #[test]
    #[cfg(feature = "serde")]
    fn test_serialize() {
        // Arrange
        let oklab = Oklab::new(0.5, 0.1, -0.1);

        // Assert
        assert_ser_tokens(
            &oklab,
            &[
                Token::Struct {
                    name: "Oklab",
                    len: 3,
                },
                Token::Str("l"),
                Token::F64(0.5),
                Token::Str("a"),
                Token::F64(0.1),
                Token::Str("b"),
                Token::F64(-0.1),
                Token::StructEnd,
            ],
        );
    }
}
