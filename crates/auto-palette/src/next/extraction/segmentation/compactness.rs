use crate::next::image::{NormalizedPosition, Size};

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

/// Computes the factor for positions, which weighs them against colors.
///
/// # Arguments
/// * `compactness` - How much distance counts against color difference.
/// * `size` - The size of the image, with at least one pixel.
/// * `count` - The number of segments, at least one.
///
/// # Returns
/// `compactness` over the length of one segment when `count` square segments tile the image.
pub(super) fn position_scale(compactness: f64, size: Size, count: usize) -> f64 {
    let pixels_per_segment = size.pixel_count() as f64 / count as f64;
    let pixels_per_side = pixels_per_segment.sqrt();
    let segment_length = pixels_per_side * NormalizedPosition::pixel_length(size);
    compactness / segment_length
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

    #[test]
    fn test_position_scale() {
        // Act: two segments of 2x2 pixels in a 4x2 image, each 0.5 long.
        let actual = position_scale(1.5, Size::new(4, 2), 2);

        // Assert
        assert_eq!(actual, 3.0);
    }
}
