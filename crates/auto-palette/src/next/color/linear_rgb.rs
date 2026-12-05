use std::sync::LazyLock;

use super::{AlphaColor, Oklab, Rgb, Srgb};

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
}

/// Decodes a gamma-encoded 8-bit sRGB color.
impl From<Rgb> for LinearRgb {
    #[inline]
    fn from(Rgb { r, g, b }: Rgb) -> Self {
        /// The linear values of the 256 gamma-encoded sRGB channel values.
        static SRGB_TO_LINEAR: LazyLock<[f64; 256]> =
            LazyLock::new(|| std::array::from_fn(|value| decode(value as f64 / 255.0)));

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

/// Converts with the inverse matrices from
/// [the original OKLab post](https://bottosson.github.io/posts/oklab/).
///
/// Colors outside the sRGB gamut have values below 0.0 or above 1.0.
impl From<Oklab> for LinearRgb {
    #[inline]
    fn from(Oklab { l, a, b }: Oklab) -> Self {
        let l_cbrt = l + 0.396_337_777_4 * a + 0.215_803_757_3 * b;
        let m_cbrt = l - 0.105_561_345_8 * a - 0.063_854_172_8 * b;
        let s_cbrt = l - 0.089_484_177_5 * a - 1.291_485_548_0 * b;
        let l = l_cbrt * l_cbrt * l_cbrt;
        let m = m_cbrt * m_cbrt * m_cbrt;
        let s = s_cbrt * s_cbrt * s_cbrt;
        Self::new(
            4.076_741_662_1 * l - 3.307_711_591_3 * m + 0.230_969_929_2 * s,
            -1.268_438_004_6 * l + 2.609_757_401_1 * m - 0.341_319_396_5 * s,
            -0.004_196_086_3 * l - 0.703_418_614_7 * m + 1.707_614_701_0 * s,
        )
    }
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
    use rstest::rstest;

    use super::*;
    use crate::assert_approx_eq;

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
        assert_approx_eq!(actual.r, expected);
        assert_approx_eq!(actual.g, expected);
        assert_approx_eq!(actual.b, expected);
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
        assert_approx_eq!(actual.r, expected);
        assert_approx_eq!(actual.g, expected);
        assert_approx_eq!(actual.b, expected);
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
        assert_approx_eq!(actual.r, expected.r, 1e-5);
        assert_approx_eq!(actual.g, expected.g, 1e-5);
        assert_approx_eq!(actual.b, expected.b, 1e-5);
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
        assert_approx_eq!(actual.r, expected, 1e-9);
        assert_approx_eq!(actual.g, expected, 1e-9);
        assert_approx_eq!(actual.b, expected, 1e-9);
    }
}
