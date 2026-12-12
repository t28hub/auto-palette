use crate::next::{extraction::normalized_position::NormalizedPosition, image::Size};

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
    use super::*;

    #[test]
    fn test_position_scale() {
        // Act: two segments of 2x2 pixels in a 4x2 image, each 0.5 long.
        let actual = position_scale(1.5, Size::new(4, 2), 2);

        // Assert
        assert_eq!(actual, 3.0);
    }
}
