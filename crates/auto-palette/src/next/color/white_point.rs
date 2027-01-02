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

    use super::*;

    #[test]
    fn test_to_xyz() {
        // Act
        let [x, y, z] = WhitePoint::D50.to_xyz();

        // Assert
        assert_abs_diff_eq!(x, 0.964_296, epsilon = 1e-6);
        assert_abs_diff_eq!(y, 1.0, epsilon = 1e-6);
        assert_abs_diff_eq!(z, 0.825_105, epsilon = 1e-6);
    }
}
