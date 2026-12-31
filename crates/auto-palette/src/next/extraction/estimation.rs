use crate::next::{
    color::{AlphaColor, Color, Oklab},
    math::{DistanceMetric, Vector},
};

/// A method that chooses one color to represent some pixels.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Estimation {
    /// Tukey's biweight, which ignores pixels far from the estimate.
    Biweight(Biweight),
}

impl Default for Estimation {
    fn default() -> Self {
        Self::Biweight(Biweight::default())
    }
}

impl Estimation {
    /// Estimates one color to represent some pixels.
    ///
    /// # Arguments
    /// * `pixels` - The pixels.
    ///
    /// # Returns
    /// The color that represents `pixels`, or `None` if there are no pixels.
    pub(crate) fn estimate(&self, pixels: &[AlphaColor<Color>]) -> Option<Color> {
        match self {
            Self::Biweight(biweight) => biweight.estimate(pixels),
        }
    }
}

/// Tukey's biweight, starting from the median of each channel, weighted by opacity.
///
/// From ["The Fitting of Power Series, Meaning Polynomials, Illustrated on Band-Spectroscopic
/// Data"](https://doi.org/10.1080/00401706.1974.10489171) (Beaton and Tukey, Technometrics 1974),
/// here with a fixed color scale and two passes.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Biweight {
    /// The color distance at which a pixel stops counting.
    scale: f64,
}

impl Biweight {
    /// The default for `scale`.
    const DEFAULT_SCALE: f64 = 0.06;

    /// The number of times the estimate is moved toward the pixels near it.
    const PASSES: usize = 2;

    /// Creates Tukey's biweight with the given scale.
    ///
    /// # Arguments
    /// * `scale` - The color distance at which a pixel stops counting.
    ///
    /// # Returns
    /// The biweight, or `None` if `scale` is not positive and finite.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "called by the builder, which is not implemented yet"
        )
    )]
    pub(crate) fn new(scale: f64) -> Option<Self> {
        if !scale.is_finite() || scale <= 0.0 {
            return None;
        }
        Some(Self { scale })
    }

    /// Estimates one color to represent some pixels.
    ///
    /// # Arguments
    /// * `pixels` - The pixels.
    ///
    /// # Returns
    /// The color that represents `pixels`, or `None` if there are no pixels.
    fn estimate(&self, pixels: &[AlphaColor<Color>]) -> Option<Color> {
        let mut estimate = find_median(pixels)?;
        for _ in 0..Self::PASSES {
            estimate = self.reweight(pixels, estimate);
        }
        Some(estimate)
    }

    /// Moves an estimate to the mean of the pixels, weighted by how close and opaque they are.
    ///
    /// # Arguments
    /// * `pixels` - The pixels.
    /// * `estimate` - The current estimate.
    ///
    /// # Returns
    /// The weighted mean, or `estimate` if no pixel counts.
    fn reweight(&self, pixels: &[AlphaColor<Color>], estimate: Color) -> Color {
        let Oklab { l, a, b } = estimate.to_oklab();
        let target = Vector([l, a, b]);
        let mut weighted_sum = Vector::default();
        let mut total_weight = 0.0;
        for pixel in pixels {
            let Oklab { l, a, b } = pixel.color().to_oklab();
            let vector = Vector([l, a, b]);

            // Tukey's weight: (1 - u²)² for u = distance / scale < 1, else 0, times the opacity.
            let distance = vector.distance(target, DistanceMetric::Euclidean);
            let ratio = distance / self.scale;
            let squared_ratio = ratio * ratio;
            let closeness = (1.0 - squared_ratio).max(0.0);
            let weight = pixel.alpha() * closeness * closeness;
            weighted_sum += vector * weight;
            total_weight += weight;
        }

        // No opaque pixel lies within the scale, so nothing pulls the estimate.
        if total_weight == 0.0 {
            return estimate;
        }
        let [l, a, b] = (weighted_sum / total_weight).0;
        Color::from_oklab(Oklab::new(l, a, b))
    }
}

impl Default for Biweight {
    fn default() -> Self {
        Self {
            scale: Self::DEFAULT_SCALE,
        }
    }
}

/// Finds the median of each channel, weighted by opacity.
///
/// # Arguments
/// * `pixels` - The pixels.
///
/// # Returns
/// The medians as a color, or `None` if there are no pixels.
fn find_median(pixels: &[AlphaColor<Color>]) -> Option<Color> {
    if pixels.is_empty() {
        return None;
    }
    let mut l_values = Vec::with_capacity(pixels.len());
    let mut a_values = Vec::with_capacity(pixels.len());
    let mut b_values = Vec::with_capacity(pixels.len());
    for pixel in pixels {
        let Oklab { l, a, b } = pixel.color().to_oklab();
        let alpha = pixel.alpha();
        l_values.push((l, alpha));
        a_values.push((a, alpha));
        b_values.push((b, alpha));
    }
    let l = find_weighted_median(&mut l_values);
    let a = find_weighted_median(&mut a_values);
    let b = find_weighted_median(&mut b_values);
    Some(Color::from_oklab(Oklab::new(l, a, b)))
}

/// Finds the first value, in ascending order, where the running weight exceeds half of the total.
///
/// # Arguments
/// * `values` - The values with their weights, at least one, reordered in place.
///
/// # Returns
/// The weighted median, or the largest value if no value has weight.
fn find_weighted_median(mut values: &mut [(f64, f64)]) -> f64 {
    // Just over half, so that rounding cannot pick the lower of two middle values.
    const HALF: f64 = 0.5 + 1e-9;

    let total_weight: f64 = values.iter().map(|(_, weight)| weight).sum();
    let mut remaining_weight = total_weight * HALF;

    // Halve the range that holds the median, which is faster than sorting all the values.
    while values.len() > 1 {
        let middle = values.len() / 2;
        values.select_nth_unstable_by(middle, |first, second| {
            let (first_value, _) = first;
            let (second_value, _) = second;
            first_value.total_cmp(second_value)
        });

        let (value, weight) = values[middle];
        let (lower, upper) = values.split_at_mut(middle);
        let lower_weight: f64 = lower.iter().map(|(_, weight)| weight).sum();
        if lower_weight > remaining_weight {
            values = lower;
        } else if lower_weight + weight > remaining_weight {
            return value;
        } else {
            remaining_weight -= lower_weight;
            values = upper;
        }
    }
    let (median, _) = values[0];
    median
}

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;
    use rstest::rstest;

    use super::*;
    use crate::next::testing::color::{color, gray};

    #[test]
    fn test_new_accepts_scale() {
        // Act
        let actual = Biweight::new(0.06);

        // Assert
        assert!(actual.is_some());
    }

    #[rstest]
    #[case::zero(0.0)]
    #[case::negative(-0.06)]
    #[case::nan(f64::NAN)]
    #[case::infinity(f64::INFINITY)]
    fn test_new_rejects_scale(#[case] scale: f64) {
        // Act
        let actual = Biweight::new(scale);

        // Assert
        assert!(actual.is_none());
    }

    #[test]
    fn test_estimate_returns_none_without_pixels() {
        // Act
        let actual = Estimation::default().estimate(&[]);

        // Assert
        assert!(actual.is_none());
    }

    #[test]
    fn test_estimate_ignores_outlier() {
        // Arrange
        let pixels = [0.0, 0.0, 0.0, 1.0].map(gray).map(AlphaColor::opaque);

        // Act
        let actual = Estimation::default().estimate(&pixels).unwrap();

        // Assert
        assert_eq!(actual, gray(0.0));
    }

    #[test]
    fn test_estimate_weights_by_opacity() {
        // Arrange
        let pixels = [
            AlphaColor::opaque(gray(0.0)),
            AlphaColor::new(gray(0.02), 0.25).unwrap(),
        ];

        // Act
        let actual = Estimation::default().estimate(&pixels).unwrap();

        // Assert
        assert_abs_diff_eq!(actual.to_oklab().l, 0.003_526, epsilon = 1e-6);
    }

    #[test]
    fn test_find_median_takes_upper_middle() {
        // Arrange
        let pixels = [0.3, 0.1].map(gray).map(AlphaColor::opaque);

        // Act
        let actual = find_median(&pixels).unwrap();

        // Assert
        assert_eq!(actual, gray(0.3));
    }

    #[test]
    fn test_find_median_weights_by_opacity() {
        // Arrange
        let pixels = [
            AlphaColor::new(gray(0.1), 0.25).unwrap(),
            AlphaColor::new(gray(0.2), 0.25).unwrap(),
            AlphaColor::opaque(gray(0.9)),
        ];

        // Act
        let actual = find_median(&pixels).unwrap();

        // Assert
        assert_eq!(actual, gray(0.9));
    }

    #[test]
    fn test_find_median_takes_upper_middle_of_equal_opacities() {
        // Arrange
        // Three times 0.8 rounds to just above half of six times 0.8.
        let pixels = [0.1, 0.1, 0.1, 0.3, 0.3, 0.3]
            .map(gray)
            .map(|color| AlphaColor::new(color, 0.8).unwrap());

        // Act
        let actual = find_median(&pixels).unwrap();

        // Assert
        assert_eq!(actual, gray(0.3));
    }

    #[test]
    fn test_find_median_of_transparent_pixels() {
        // Arrange
        let pixels = [0.1, 0.3, 0.2].map(gray).map(AlphaColor::transparent);

        // Act
        let actual = find_median(&pixels).unwrap();

        // Assert
        assert_eq!(actual, gray(0.3));
    }

    #[test]
    fn test_find_median_mixes_channels_of_different_pixels() {
        // Arrange
        let pixels = [
            AlphaColor::opaque(color(0.1, 0.0, -0.1)),
            AlphaColor::opaque(color(0.2, 0.1, 0.0)),
            AlphaColor::opaque(color(0.3, -0.1, 0.1)),
        ];

        // Act
        let actual = find_median(&pixels).unwrap();

        // Assert
        assert_eq!(actual, gray(0.2));
    }

    #[test]
    fn test_reweight_weights_by_closeness() {
        // Arrange
        let pixels = [0.0, 0.04].map(gray).map(AlphaColor::opaque);

        // Act
        let actual = Biweight::default().reweight(&pixels, gray(0.03));

        // Assert
        assert_abs_diff_eq!(actual.to_oklab().l, 0.025_077, epsilon = 1e-6);
    }

    #[test]
    fn test_reweight_keeps_estimate_when_every_pixel_is_far() {
        // Arrange
        let pixels = [AlphaColor::opaque(gray(0.0))];

        // Act
        let actual = Biweight::default().reweight(&pixels, gray(1.0));

        // Assert
        assert_eq!(actual, gray(1.0));
    }

    #[test]
    fn test_reweight_keeps_estimate_with_tiny_scale() {
        // Arrange
        let biweight = Biweight::new(1e-200).unwrap();
        let pixels = [AlphaColor::opaque(gray(0.5))];

        // Act
        let actual = biweight.reweight(&pixels, gray(0.5));

        // Assert
        assert_eq!(actual, gray(0.5));
    }

    #[test]
    fn test_reweight_takes_mean_with_huge_scale() {
        // Arrange
        let biweight = Biweight::new(1e200).unwrap();
        let pixels = [0.0, 1.0].map(gray).map(AlphaColor::opaque);

        // Act
        let actual = biweight.reweight(&pixels, gray(1.0));

        // Assert
        assert_eq!(actual, gray(0.5));
    }
}
