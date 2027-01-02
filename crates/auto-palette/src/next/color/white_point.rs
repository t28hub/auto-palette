/// A white that the values of a color space are relative to, as a CIE xy chromaticity.
///
/// The constants use the values of [CSS Color 4](https://www.w3.org/TR/css-color-4/#white-point).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct WhitePoint {
    x: f64,
    y: f64,
}

impl WhitePoint {
    /// The warm white of CIELAB in CSS.
    pub(crate) const D50: Self = Self {
        x: 0.3457,
        y: 0.3585,
    };

    /// The daylight white of sRGB, and of XYZ in CSS.
    pub(crate) const D65: Self = Self {
        x: 0.3127,
        y: 0.3290,
    };

    /// Converts the white point to XYZ.
    ///
    /// # Returns
    /// The X, Y, and Z values, with Y at 1.0.
    pub(crate) const fn to_xyz(self) -> [f64; 3] {
        let Self { x, y } = self;
        [x / y, 1.0, (1.0 - x - y) / y]
    }
}

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::d50(WhitePoint::D50, 0.964_296, 0.825_105)]
    #[case::d65(WhitePoint::D65, 0.950_456, 1.089_058)]
    fn test_to_xyz(#[case] white_point: WhitePoint, #[case] x: f64, #[case] z: f64) {
        // Act
        let actual = white_point.to_xyz();

        // Assert
        assert_abs_diff_eq!(actual[0], x, epsilon = 1e-6);
        assert_eq!(actual[1], 1.0);
        assert_abs_diff_eq!(actual[2], z, epsilon = 1e-6);
    }
}
