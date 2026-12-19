use crate::next::{
    extraction::point::Scale,
    image::{NormalizedPosition, Size},
};

/// Checks whether `compactness` can weigh positions against colors.
///
/// # Arguments
/// * `compactness` - How much distance counts against color difference.
///
/// # Returns
/// `true` if `compactness` is finite and not negative.
pub(super) fn is_valid(compactness: f64) -> bool {
    compactness.is_finite() && compactness >= 0.0
}

/// Computes the factors for colors and positions, which weigh them against each other.
///
/// # Arguments
/// * `compactness` - How much distance counts against color difference.
/// * `size` - The size of the image, with at least one pixel.
/// * `count` - The number of segments, at least one.
///
/// # Returns
/// The side of `count` squares tiling the image, and `compactness`, each over the larger.
pub(super) fn scale(compactness: f64, size: Size, count: usize) -> Scale {
    let pixels_per_segment = size.pixel_count() as f64 / count as f64;
    let pixels_per_side = pixels_per_segment.sqrt();
    let segment_length = pixels_per_side * NormalizedPosition::pixel_length(size);
    // `f64::hypot` would also bound them, but its precision varies by platform and changes labels.
    let larger = segment_length.max(compactness);
    Scale::new(segment_length / larger, compactness / larger)
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::zero(0.0, true)]
    #[case::positive(0.1, true)]
    #[case::negative(-0.1, false)]
    #[case::nan(f64::NAN, false)]
    #[case::infinity(f64::INFINITY, false)]
    fn test_is_valid(#[case] compactness: f64, #[case] expected: bool) {
        // Act
        let actual = is_valid(compactness);

        // Assert
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case::shorter(0.375, Scale::new(1.0, 0.75))]
    #[case::longer(2.0, Scale::new(0.25, 1.0))]
    #[case::zero(0.0, Scale::new(1.0, 0.0))]
    #[case::largest(f64::MAX, Scale::new(0.5 / f64::MAX, 1.0))]
    fn test_scale(#[case] compactness: f64, #[case] expected: Scale) {
        // Act: two segments of 2x2 pixels in a 4x2 image, each 0.5 long.
        let actual = scale(compactness, Size::new(4, 2), 2);

        // Assert
        assert_eq!(actual, expected);
    }
}
