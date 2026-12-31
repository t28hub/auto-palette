use super::{Color, Oklab, toe::apply_toe};
use crate::next::math::Vector;

/// A formula for the difference between two colors.
///
/// From [CSS Color 4](https://www.w3.org/TR/css-color-4/#color-difference-code).
#[derive(Debug, Clone, Copy)]
pub(crate) enum DeltaE {
    /// ΔEOK, the Euclidean distance in OKLab.
    Ok,
    /// ΔEOKr2, ΔEOK with the lightness through Ottosson's toe and a and b doubled.
    Okr2,
}

impl DeltaE {
    /// Measures the difference between two colors.
    ///
    /// # Arguments
    /// * `reference` - The color to measure from.
    /// * `sample` - The color to measure.
    ///
    /// # Returns
    /// The difference between `reference` and `sample`, 0.0 for the same color.
    #[inline]
    pub(crate) fn difference(self, reference: Color, sample: Color) -> f64 {
        self.difference_oklab(reference.to_oklab(), sample.to_oklab())
    }

    /// Measures the difference between two colors in OKLab, even with values that are not finite.
    ///
    /// # Arguments
    /// * `reference` - The color to measure from.
    /// * `sample` - The color to measure.
    ///
    /// # Returns
    /// The difference between `reference` and `sample`, 0.0 for the same color.
    #[inline]
    pub(crate) fn difference_oklab(self, reference: Oklab, sample: Oklab) -> f64 {
        match self {
            Self::Ok => {
                let delta_l = reference.l - sample.l;
                let delta_a = reference.a - sample.a;
                let delta_b = reference.b - sample.b;
                (delta_l * delta_l + delta_a * delta_a + delta_b * delta_b).sqrt()
            }
            Self::Okr2 => {
                let delta_l = apply_toe(reference.l) - apply_toe(sample.l);
                let delta_a = 2.0 * (reference.a - sample.a);
                let delta_b = 2.0 * (reference.b - sample.b);
                (delta_l * delta_l + delta_a * delta_a + delta_b * delta_b).sqrt()
            }
        }
    }

    /// Embeds a color in the space where this difference is the Euclidean distance.
    ///
    /// # Arguments
    /// * `color` - The color to embed.
    ///
    /// # Returns
    /// The coordinates of `color` in that space.
    #[inline]
    pub(crate) fn embed(self, color: Color) -> Vector<3> {
        let oklab = color.to_oklab();
        match self {
            Self::Ok => Vector([oklab.l, oklab.a, oklab.b]),
            Self::Okr2 => Vector([apply_toe(oklab.l), 2.0 * oklab.a, 2.0 * oklab.b]),
        }
    }
}

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;
    use rstest::rstest;

    use super::*;
    use crate::next::{math::DistanceMetric, testing::color::color};

    #[test]
    fn test_difference_ok() {
        // Arrange
        let reference = color(0.5, 0.0, 0.0);
        let sample = color(0.5, 0.03, 0.04);

        // Act
        let actual = DeltaE::Ok.difference(reference, sample);

        // Assert
        assert_abs_diff_eq!(actual, 0.05, epsilon = 1e-6);
    }

    #[test]
    fn test_difference_okr2_doubles_chroma() {
        // Arrange
        let reference = color(0.5, 0.0, 0.0);
        let sample = color(0.5, 0.03, 0.04);

        // Act
        let actual = DeltaE::Okr2.difference(reference, sample);

        // Assert
        assert_abs_diff_eq!(actual, 0.1, epsilon = 1e-6);
    }

    #[test]
    fn test_difference_okr2_shrinks_for_dark_colors() {
        // Arrange
        let reference = color(0.05, 0.0, 0.0);
        let sample = color(0.1, 0.0, 0.0);

        // Act
        let actual = DeltaE::Okr2.difference(reference, sample);

        // Assert
        assert_abs_diff_eq!(actual, 0.018_553, epsilon = 1e-6);
    }

    #[rstest]
    #[case::ok(DeltaE::Ok, 0.5, 0.03, 0.04)]
    #[case::okr2(DeltaE::Okr2, 0.421_141, 0.06, 0.08)]
    fn test_embed(#[case] delta_e: DeltaE, #[case] l: f64, #[case] a: f64, #[case] b: f64) {
        // Arrange
        let color = color(0.5, 0.03, 0.04);

        // Act
        let actual = delta_e.embed(color);

        // Assert
        let [actual_l, actual_a, actual_b] = actual.0;
        assert_abs_diff_eq!(actual_l, l, epsilon = 1e-6);
        assert_abs_diff_eq!(actual_a, a, epsilon = 1e-6);
        assert_abs_diff_eq!(actual_b, b, epsilon = 1e-6);
    }

    #[rstest]
    #[case::ok(DeltaE::Ok)]
    #[case::okr2(DeltaE::Okr2)]
    fn test_embed_keeps_difference(#[case] delta_e: DeltaE) {
        // Arrange
        let reference = color(0.2, 0.03, -0.01);
        let sample = color(0.6, -0.02, 0.04);

        // Act
        let actual = delta_e
            .embed(reference)
            .distance(delta_e.embed(sample), DistanceMetric::Euclidean);

        // Assert
        assert_eq!(actual, delta_e.difference(reference, sample));
    }
}
