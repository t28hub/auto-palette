use std::sync::LazyLock;

use super::{AlphaColor, Oklab, Rgb, Srgb, rgb::MAX_CHANNEL};
use crate::next::math::{Matrix, Vector};

/// A color in linear sRGB.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct LinearRgb {
    /// The red value, from 0.0 to 1.0 inside the gamut.
    pub(crate) r: f64,
    /// The green value, from 0.0 to 1.0 inside the gamut.
    pub(crate) g: f64,
    /// The blue value, from 0.0 to 1.0 inside the gamut.
    pub(crate) b: f64,
}

impl LinearRgb {
    /// Creates a color in linear sRGB from its red, green, and blue values.
    ///
    /// # Arguments
    /// * `r` - The red value.
    /// * `g` - The green value.
    /// * `b` - The blue value.
    ///
    /// # Returns
    /// A linear sRGB color with the given `r`, `g`, and `b` values.
    #[inline]
    pub(crate) const fn new(r: f64, g: f64, b: f64) -> Self {
        Self { r, g, b }
    }

    /// Computes the [relative luminance] of WCAG.
    ///
    /// # Returns
    /// The luminance, from 0.0 for black to 1.0 for white.
    ///
    /// [relative luminance]: https://www.w3.org/TR/WCAG22/#dfn-relative-luminance
    #[inline]
    pub(crate) fn compute_luminance(self) -> f64 {
        0.2126 * self.r + 0.7152 * self.g + 0.0722 * self.b
    }
}

/// Decodes a gamma-encoded 8-bit sRGB color.
impl From<Rgb> for LinearRgb {
    #[inline]
    fn from(Rgb { r, g, b }: Rgb) -> Self {
        /// The linear values of the 256 gamma-encoded sRGB channel values.
        static SRGB_TO_LINEAR: LazyLock<[f64; 256]> =
            LazyLock::new(|| std::array::from_fn(|value| decode(value as f64 / MAX_CHANNEL)));

        let table: &[f64; 256] = &SRGB_TO_LINEAR;
        Self::new(
            table[usize::from(r)],
            table[usize::from(g)],
            table[usize::from(b)],
        )
    }
}

/// Decodes with the sRGB transfer function, keeping the sign of values outside the gamut.
impl From<Srgb> for LinearRgb {
    #[inline]
    fn from(Srgb { r, g, b }: Srgb) -> Self {
        Self::new(decode(r), decode(g), decode(b))
    }
}

/// Decodes one gamma-encoded channel value.
///
/// # Arguments
/// * `value` - The gamma-encoded value.
///
/// # Returns
/// The linear value, with the sign of `value`.
fn decode(value: f64) -> f64 {
    let magnitude = value.abs();
    let decoded = if magnitude <= 0.040_45 {
        magnitude / 12.92
    } else {
        ((magnitude + 0.055) / 1.055).powf(2.4)
    };
    decoded.copysign(value)
}

/// The matrix from OKLab to the cube roots of the cone responses L, M, and S.
///
/// `OKLabtoLMS` of [CSS Color 4](https://www.w3.org/TR/css-color-4/#color-conversion-code).
const OKLAB_TO_LMS: Matrix<3, 3> = Matrix([
    [1.0, 0.396_337_777_376_174_9, 0.215_803_757_309_913_6],
    [1.0, -0.105_561_345_815_658_6, -0.063_854_172_825_813_3],
    [1.0, -0.089_484_177_529_811_9, -1.291_485_548_019_409_2],
]);

/// The matrix from the cone responses L, M, and S to linear sRGB.
///
/// The product of `XYZ_to_lin_sRGB` and `LMStoXYZ` of
/// [CSS Color 4](https://www.w3.org/TR/css-color-4/#color-conversion-code).
const LMS_TO_LINEAR_RGB: Matrix<3, 3> = Matrix([
    [
        4.076_741_636_075_957,
        -3.307_711_539_258_061_6,
        0.230_969_903_182_104_4,
    ],
    [
        -1.268_437_973_285_031_7,
        2.609_757_349_287_688_7,
        -0.341_319_376_002_657_3,
    ],
    [
        -0.004_196_076_138_675_6,
        -0.703_418_617_935_936_2,
        1.707_614_694_074_611_7,
    ],
]);

/// Converts through the cone responses L, M, and S.
///
/// Colors outside the sRGB gamut have values below 0.0 or above 1.0.
impl From<Oklab> for LinearRgb {
    #[inline]
    fn from(oklab: Oklab) -> Self {
        let [l, m, s] = compute_lms_cbrt(oklab);
        convert_lms([l * l * l, m * m * m, s * s * s])
    }
}

/// Computes the cube roots of the cone responses L, M, and S.
///
/// # Arguments
/// * `oklab` - The color in OKLab.
///
/// # Returns
/// The cube roots of L, M, and S.
#[inline]
pub(super) fn compute_lms_cbrt(Oklab { l, a, b }: Oklab) -> [f64; 3] {
    let Vector(lms) = OKLAB_TO_LMS * Vector([l, a, b]);
    lms
}

/// Converts the cone responses L, M, and S to linear sRGB.
///
/// # Arguments
/// * `lms` - The cone responses.
///
/// # Returns
/// The color in linear sRGB.
#[inline]
pub(super) fn convert_lms([l, m, s]: [f64; 3]) -> LinearRgb {
    // Each row sums to 1.0, so taking S out and adding it back keeps the channels of a gray equal.
    let Vector([r, g, b]) = LMS_TO_LINEAR_RGB * Vector([l - s, m - s, 0.0]);
    LinearRgb::new(s + r, s + g, s + b)
}

/// Computes the XYZ offsets of a color from the gray with the same red value.
///
/// A gray is a scaled white, so adding the offsets to it keeps a gray free of rounding errors.
///
/// # Arguments
/// * `rgb` - The color in linear sRGB.
///
/// # Returns
/// The offsets in XYZ relative to the D65 white, at exactly 0.0 for a gray.
#[inline]
pub(super) fn compute_xyz_offsets(LinearRgb { r, g, b }: LinearRgb) -> Vector<3> {
    /// The matrix from the green and blue of linear sRGB to XYZ.
    ///
    /// `lin_sRGB_to_XYZ` of
    /// [CSS Color 4](https://www.w3.org/TR/css-color-4/#color-conversion-code), without the column
    /// of red.
    const GREEN_BLUE_TO_XYZ: Matrix<3, 2> = Matrix([
        [87_881.0 / 245_763.0, 12_673.0 / 70_218.0],
        [175_762.0 / 245_763.0, 12_673.0 / 175_545.0],
        [87_881.0 / 737_289.0, 1_001_167.0 / 1_053_270.0],
    ]);

    GREEN_BLUE_TO_XYZ * Vector([g - r, b - r])
}

/// Decodes the color to linear sRGB and scales the alpha to 0.0 to 1.0.
impl From<AlphaColor<Rgb, u8>> for AlphaColor<LinearRgb> {
    #[inline]
    fn from(color: AlphaColor<Rgb, u8>) -> Self {
        AlphaColor::<Rgb>::from(color).map_color(LinearRgb::from)
    }
}

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::black(LinearRgb::new(0.0, 0.0, 0.0), 0.0)]
    #[case::white(LinearRgb::new(1.0, 1.0, 1.0), 1.0)]
    #[case::red(LinearRgb::new(1.0, 0.0, 0.0), 0.2126)]
    #[case::green(LinearRgb::new(0.0, 1.0, 0.0), 0.7152)]
    #[case::blue(LinearRgb::new(0.0, 0.0, 1.0), 0.0722)]
    fn test_compute_luminance(#[case] rgb: LinearRgb, #[case] expected: f64) {
        // Act
        let actual = rgb.compute_luminance();

        // Assert
        assert_abs_diff_eq!(actual, expected, epsilon = 1e-6);
    }

    #[rstest]
    #[case::black(0, 0.0)]
    #[case::linear_segment(10, 10.0 / 255.0 / 12.92)]
    #[case::middle(128, 0.215_860_500_2)]
    #[case::white(255, 1.0)]
    fn test_from_rgb(#[case] value: u8, #[case] expected: f64) {
        // Arrange
        let rgb = Rgb::new(value, value, value);

        // Act
        let actual = LinearRgb::from(rgb);

        // Assert
        assert_abs_diff_eq!(actual.r, expected, epsilon = 1e-6);
        assert_abs_diff_eq!(actual.g, expected, epsilon = 1e-6);
        assert_abs_diff_eq!(actual.b, expected, epsilon = 1e-6);
    }

    #[rstest]
    #[case::black(0, 0.0)]
    #[case::middle(128, 0.215_860_500_2)]
    #[case::white(255, 1.0)]
    fn test_from_rgb_with_alpha(#[case] value: u8, #[case] expected: f64) {
        // Arrange
        let color = AlphaColor::new_u8(Rgb::new(value, value, value), 51);

        // Act
        let actual = AlphaColor::<LinearRgb>::from(color).color();

        // Assert
        assert_abs_diff_eq!(actual.r, expected, epsilon = 1e-6);
        assert_abs_diff_eq!(actual.g, expected, epsilon = 1e-6);
        assert_abs_diff_eq!(actual.b, expected, epsilon = 1e-6);
    }

    #[rstest]
    #[case::black(Oklab::new(0.0, 0.0, 0.0), LinearRgb::new(0.0, 0.0, 0.0))]
    #[case::white(Oklab::new(1.0, 0.0, 0.0), LinearRgb::new(1.0, 1.0, 1.0))]
    #[case::red(
        Oklab::new(0.627_955, 0.224_863, 0.125_846),
        LinearRgb::new(1.0, 0.0, 0.0)
    )]
    #[case::green(Oklab::new(0.866_440, -0.233_888, 0.179_498), LinearRgb::new(0.0, 1.0, 0.0))]
    #[case::blue(Oklab::new(0.452_014, -0.032_457, -0.311_528), LinearRgb::new(0.0, 0.0, 1.0))]
    fn test_from_oklab(#[case] oklab: Oklab, #[case] expected: LinearRgb) {
        // Act
        let actual = LinearRgb::from(oklab);

        // Assert
        assert_abs_diff_eq!(actual.r, expected.r, epsilon = 1e-5);
        assert_abs_diff_eq!(actual.g, expected.g, epsilon = 1e-5);
        assert_abs_diff_eq!(actual.b, expected.b, epsilon = 1e-5);
    }

    #[rstest]
    #[case::middle(0.6)]
    #[case::white(1.0)]
    fn test_from_oklab_gray_with_equal_channels(#[case] l: f64) {
        // Arrange
        let oklab = Oklab::new(l, 0.0, 0.0);
        let value = l * l * l;

        // Act
        let actual = LinearRgb::from(oklab);

        // Assert
        assert_eq!(actual, LinearRgb::new(value, value, value));
    }

    #[rstest]
    #[case::middle(128.0 / 255.0, 0.215_860_500_2)]
    #[case::below_gamut(-128.0 / 255.0, -0.215_860_500_2)]
    fn test_from_srgb(#[case] value: f64, #[case] expected: f64) {
        // Arrange
        let srgb = Srgb::new(value, value, value);

        // Act
        let actual = LinearRgb::from(srgb);

        // Assert
        assert_abs_diff_eq!(actual.r, expected, epsilon = 1e-9);
        assert_abs_diff_eq!(actual.g, expected, epsilon = 1e-9);
        assert_abs_diff_eq!(actual.b, expected, epsilon = 1e-9);
    }
}
