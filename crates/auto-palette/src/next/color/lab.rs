use std::fmt;

use super::{LinearRgb, WhitePoint};
use crate::next::math::{Matrix, Vector, round};

/// A color in CIELAB with the D50 white point, as in CSS.
///
/// Libraries that use the D65 white point give other values for the same color.
///
/// See [`Color`](super::Color) for an example.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[non_exhaustive]
pub struct Lab {
    /// The perceived lightness, 0.0 for black and 100.0 for white.
    pub l: f64,
    /// The green (negative) to red (positive) axis, from about -79 to 94 for sRGB colors.
    pub a: f64,
    /// The blue (negative) to yellow (positive) axis, from about -112 to 93 for sRGB colors.
    pub b: f64,
}

impl Lab {
    /// Creates a color in CIELAB from its lightness and two color axes.
    ///
    /// # Arguments
    /// * `l` - The lightness.
    /// * `a` - The green-red value.
    /// * `b` - The blue-yellow value.
    ///
    /// # Returns
    /// A CIELAB color with the given `l`, `a`, and `b` values.
    #[inline]
    pub(crate) const fn new(l: f64, a: f64, b: f64) -> Self {
        Self { l, a, b }
    }
}

/// Formats the color as `lab()` in CSS, with up to 2 decimal places.
impl fmt::Display for Lab {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let l = round(self.l, 2);
        let a = round(self.a, 2);
        let b = round(self.b, 2);
        write!(f, "lab({l} {a} {b})")
    }
}

/// The matrix from the green and blue of linear sRGB to XYZ relative to the D65 white.
///
/// `lin_sRGB_to_XYZ` of [CSS Color 4](https://www.w3.org/TR/css-color-4/#color-conversion-code),
/// without the column of red.
const GREEN_BLUE_TO_XYZ: Matrix<3, 2> = Matrix([
    [87_881.0 / 245_763.0, 12_673.0 / 70_218.0],
    [175_762.0 / 245_763.0, 12_673.0 / 175_545.0],
    [87_881.0 / 737_289.0, 1_001_167.0 / 1_053_270.0],
]);

/// The matrix that adapts XYZ from the D65 white to the D50 white.
///
/// `D65_to_D50` of [CSS Color 4](https://www.w3.org/TR/css-color-4/#color-conversion-code).
const D65_TO_D50: Matrix<3, 3> = Matrix([
    [
        1.047_929_792_544_996_9,
        0.022_946_870_601_609_652,
        -0.050_192_266_289_205_24,
    ],
    [
        0.029_627_808_770_055_99,
        0.990_434_426_753_879_9,
        -0.017_073_799_063_418_826,
    ],
    [
        -0.009_243_040_646_204_504,
        0.015_055_191_490_298_152,
        0.751_874_281_428_137_1,
    ],
]);

/// Converts through XYZ relative to the D50 white.
impl From<LinearRgb> for Lab {
    fn from(LinearRgb { r, g, b }: LinearRgb) -> Self {
        // A gray is a scaled white, so offsets from red keep its a and b at exactly 0.0.
        let offsets = Vector([g - r, b - r]);
        let Vector([x, y, z]) = D65_TO_D50 * (GREEN_BLUE_TO_XYZ * offsets);

        let [white_x, _, white_z] = WhitePoint::D50.to_xyz();
        let x = compress(r + x / white_x);
        let y = compress(r + y);
        let z = compress(r + z / white_z);
        Self::new(116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z))
    }
}

/// Compresses one XYZ value with the transfer function of CIELAB.
///
/// # Arguments
/// * `value` - The value relative to the white point.
///
/// # Returns
/// The cube root of `value`, or a value on a straight line if `value` is near or below 0.0.
fn compress(value: f64) -> f64 {
    /// The value where the linear segment meets the cube root.
    const EPSILON: f64 = 216.0 / 24_389.0;
    /// The slope of the lightness in the linear segment.
    const KAPPA: f64 = 24_389.0 / 27.0;

    if value > EPSILON {
        value.cbrt()
    } else {
        (KAPPA * value + 16.0) / 116.0
    }
}

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;
    use rstest::rstest;
    #[cfg(feature = "serde")]
    use serde_test::{Token, assert_ser_tokens};

    use super::*;
    use crate::next::color::Rgb;

    #[rstest]
    #[case::without_trailing_zeros(Lab::new(54.5, -10.0, -0.25), "lab(54.5 -10 -0.25)")]
    #[case::without_decimal_points(Lab::new(100.0, 0.0, 0.0), "lab(100 0 0)")]
    #[case::rounded(Lab::new(54.290_541, 80.804_928, 69.890_965), "lab(54.29 80.8 69.89)")]
    fn test_display(#[case] lab: Lab, #[case] expected: &str) {
        // Act
        let actual = lab.to_string();

        // Assert
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case::red(Rgb::new(255, 0, 0), 54.290_541, 80.804_928, 69.890_965)]
    #[case::yellow(Rgb::new(255, 255, 0), 97.607_008, -15.749_828, 93.393_591)]
    #[case::lime(Rgb::new(0, 255, 0), 87.818_534, -79.271_061, 80.994_581)]
    #[case::cyan(Rgb::new(0, 255, 255), 90.666_012, -50.656_505, -14.961_671)]
    #[case::blue(Rgb::new(0, 0, 255), 29.568_302, 68.287_365, -112.029_710)]
    #[case::magenta(Rgb::new(255, 0, 255), 60.168_941, 93.539_586, -60.500_803)]
    #[case::hotpink(Rgb::new(255, 105, 180), 65.859_890, 63.257_722, -9.643_858)]
    #[case::linear_segment(Rgb::new(0, 0, 1), 0.016_620, 0.103_709, -0.380_463)]
    fn test_from_linear_rgb(#[case] rgb: Rgb, #[case] l: f64, #[case] a: f64, #[case] b: f64) {
        // Act
        let actual = Lab::from(LinearRgb::from(rgb));

        // Assert
        assert_abs_diff_eq!(actual.l, l, epsilon = 1e-6);
        assert_abs_diff_eq!(actual.a, a, epsilon = 1e-6);
        assert_abs_diff_eq!(actual.b, b, epsilon = 1e-6);
    }

    #[rstest]
    #[case::black(Rgb::new(0, 0, 0), 0.0)]
    #[case::dark(Rgb::new(10, 10, 10), 2.741_748)]
    #[case::middle(Rgb::new(128, 128, 128), 53.585_013)]
    #[case::white(Rgb::new(255, 255, 255), 100.0)]
    fn test_from_linear_rgb_gray_without_chroma(#[case] rgb: Rgb, #[case] l: f64) {
        // Act
        let actual = Lab::from(LinearRgb::from(rgb));

        // Assert
        assert_abs_diff_eq!(actual.l, l, epsilon = 1e-6);
        assert_eq!((actual.a, actual.b), (0.0, 0.0));
    }

    #[test]
    #[cfg(feature = "serde")]
    fn test_serialize() {
        // Arrange
        let lab = Lab::new(50.0, 10.0, -10.0);

        // Assert
        assert_ser_tokens(
            &lab,
            &[
                Token::Struct {
                    name: "Lab",
                    len: 3,
                },
                Token::Str("l"),
                Token::F64(50.0),
                Token::Str("a"),
                Token::F64(10.0),
                Token::Str("b"),
                Token::F64(-10.0),
                Token::StructEnd,
            ],
        );
    }
}
