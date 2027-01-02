use std::fmt;

use super::{LinearRgb, WhitePoint, linear_rgb::compute_xyz_offsets};
use crate::next::math::{Vector, round};

/// A color in CIE XYZ with the D65 white point, as `xyz` in CSS.
///
/// See [`Color`](super::Color) for an example.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[non_exhaustive]
pub struct Xyz {
    /// The X value, from 0.0 to about 0.95 for sRGB colors.
    pub x: f64,
    /// The luminance, 0.0 for black and 1.0 for white.
    pub y: f64,
    /// The Z value, from 0.0 to about 1.09 for sRGB colors.
    pub z: f64,
}

impl Xyz {
    /// Creates a color in CIE XYZ from its X, Y, and Z values.
    ///
    /// # Arguments
    /// * `x` - The X value.
    /// * `y` - The luminance.
    /// * `z` - The Z value.
    ///
    /// # Returns
    /// A CIE XYZ color with the given `x`, `y`, and `z` values.
    #[inline]
    pub(crate) const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }
}

/// Formats the color as `color(xyz)` in CSS, with up to 5 decimal places.
impl fmt::Display for Xyz {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let x = round(self.x, 5);
        let y = round(self.y, 5);
        let z = round(self.z, 5);
        write!(f, "color(xyz {x} {y} {z})")
    }
}

impl From<LinearRgb> for Xyz {
    #[inline]
    fn from(rgb: LinearRgb) -> Self {
        let Vector([x, y, z]) = compute_xyz_offsets(rgb);
        let [white_x, _, white_z] = WhitePoint::D65.to_xyz();

        let gray = rgb.r;
        Self::new(gray * white_x + x, gray + y, gray * white_z + z)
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
    #[case::without_trailing_zeros(Xyz::new(0.25, 0.5, 0.125), "color(xyz 0.25 0.5 0.125)")]
    #[case::without_decimal_points(Xyz::new(0.0, 1.0, 0.0), "color(xyz 0 1 0)")]
    #[case::rounded(
        Xyz::new(0.412_390_8, 0.212_639_0, 0.019_330_8),
        "color(xyz 0.41239 0.21264 0.01933)"
    )]
    fn test_display(#[case] xyz: Xyz, #[case] expected: &str) {
        // Act
        let actual = xyz.to_string();

        // Assert
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case::black(Rgb::new(0, 0, 0), 0.0, 0.0, 0.0)]
    #[case::gray(Rgb::new(128, 128, 128), 0.205_165_892, 0.215_860_500, 0.235_084_551)]
    #[case::red(Rgb::new(255, 0, 0), 0.412_390_799, 0.212_639_006, 0.019_330_819)]
    #[case::yellow(Rgb::new(255, 255, 0), 0.769_975_139, 0.927_807_685, 0.138_525_599)]
    #[case::lime(Rgb::new(0, 255, 0), 0.357_584_339, 0.715_168_679, 0.119_194_780)]
    #[case::cyan(Rgb::new(0, 255, 255), 0.538_065_128, 0.787_360_994, 1.069_726_932)]
    #[case::blue(Rgb::new(0, 0, 255), 0.180_480_788, 0.072_192_315, 0.950_532_152)]
    #[case::magenta(Rgb::new(255, 0, 255), 0.592_871_588, 0.284_831_321, 0.969_862_971)]
    #[case::hotpink(Rgb::new(255, 105, 180), 0.545_277_761, 0.346_615_456, 0.470_002_018)]
    fn test_from_linear_rgb(#[case] rgb: Rgb, #[case] x: f64, #[case] y: f64, #[case] z: f64) {
        // Act
        let actual = Xyz::from(LinearRgb::from(rgb));

        // Assert
        assert_abs_diff_eq!(actual.x, x, epsilon = 1e-8);
        assert_abs_diff_eq!(actual.y, y, epsilon = 1e-8);
        assert_abs_diff_eq!(actual.z, z, epsilon = 1e-8);
    }

    #[test]
    fn test_from_linear_rgb_white_at_white_point() {
        // Arrange
        let rgb = LinearRgb::new(1.0, 1.0, 1.0);

        // Act
        let actual = Xyz::from(rgb);

        // Assert
        assert_eq!([actual.x, actual.y, actual.z], WhitePoint::D65.to_xyz());
    }

    #[test]
    #[cfg(feature = "serde")]
    fn test_serialize() {
        // Arrange
        let xyz = Xyz::new(0.25, 0.5, 0.125);

        // Assert
        assert_ser_tokens(
            &xyz,
            &[
                Token::Struct {
                    name: "Xyz",
                    len: 3,
                },
                Token::Str("x"),
                Token::F64(0.25),
                Token::Str("y"),
                Token::F64(0.5),
                Token::Str("z"),
                Token::F64(0.125),
                Token::StructEnd,
            ],
        );
    }
}
