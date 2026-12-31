use super::LinearRgb;

/// A color in gamma-encoded sRGB, each channel from 0.0 to 1.0 inside the gamut.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Srgb {
    /// The red value.
    pub(crate) r: f64,
    /// The green value.
    pub(crate) g: f64,
    /// The blue value.
    pub(crate) b: f64,
}

impl Srgb {
    /// Creates a color in gamma-encoded sRGB from its red, green, and blue values.
    ///
    /// # Arguments
    /// * `r` - The red value.
    /// * `g` - The green value.
    /// * `b` - The blue value.
    ///
    /// # Returns
    /// An sRGB color with the given `r`, `g`, and `b` values.
    #[inline]
    pub(crate) const fn new(r: f64, g: f64, b: f64) -> Self {
        Self { r, g, b }
    }

    /// Checks whether the color is inside the sRGB gamut.
    ///
    /// # Returns
    /// `true` if every channel is from 0.0 to 1.0.
    #[inline]
    pub(crate) fn is_in_gamut(self) -> bool {
        [self.r, self.g, self.b]
            .iter()
            .all(|value| (0.0..=1.0).contains(value))
    }

    /// Clamps each channel into the sRGB gamut.
    ///
    /// # Returns
    /// The color with each channel clamped to 0.0 to 1.0.
    #[inline]
    pub(crate) fn clamp(self) -> Self {
        Self::new(
            self.r.clamp(0.0, 1.0),
            self.g.clamp(0.0, 1.0),
            self.b.clamp(0.0, 1.0),
        )
    }
}

/// Encodes with the sRGB transfer function, keeping the sign of values outside the gamut.
impl From<LinearRgb> for Srgb {
    #[inline]
    fn from(LinearRgb { r, g, b }: LinearRgb) -> Self {
        Self::new(encode(r), encode(g), encode(b))
    }
}

/// Encodes one linear channel value.
///
/// # Arguments
/// * `value` - The linear value.
///
/// # Returns
/// The gamma-encoded value, with the sign of `value`.
fn encode(value: f64) -> f64 {
    let magnitude = value.abs();
    let encoded = if magnitude <= 0.003_130_8 {
        12.92 * magnitude
    } else {
        1.055 * magnitude.powf(1.0 / 2.4) - 0.055
    };
    encoded.copysign(value)
}

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::black(0.0, 0.0)]
    #[case::linear_segment(0.001, 0.012_92)]
    #[case::middle(0.215_860_500_2, 128.0 / 255.0)]
    #[case::white(1.0, 1.0)]
    #[case::below_gamut(-0.215_860_500_2, -128.0 / 255.0)]
    fn test_from_linear_rgb(#[case] value: f64, #[case] expected: f64) {
        // Arrange
        let linear = LinearRgb::new(value, value, value);

        // Act
        let actual = Srgb::from(linear);

        // Assert
        assert_abs_diff_eq!(actual.r, expected, epsilon = 1e-9);
        assert_abs_diff_eq!(actual.g, expected, epsilon = 1e-9);
        assert_abs_diff_eq!(actual.b, expected, epsilon = 1e-9);
    }

    #[rstest]
    #[case::inside(Srgb::new(0.0, 0.5, 1.0), true)]
    #[case::below(Srgb::new(-0.01, 0.5, 0.5), false)]
    #[case::above(Srgb::new(0.5, 1.01, 0.5), false)]
    fn test_is_in_gamut(#[case] srgb: Srgb, #[case] expected: bool) {
        // Act
        let actual = srgb.is_in_gamut();

        // Assert
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_clamp() {
        // Arrange
        let srgb = Srgb::new(-0.2, 0.5, 1.3);

        // Act
        let actual = srgb.clamp();

        // Assert
        assert_eq!(actual, Srgb::new(0.0, 0.5, 1.0));
    }
}
