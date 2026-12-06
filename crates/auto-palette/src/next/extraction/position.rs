use crate::next::{
    image::Size,
    math::{DistanceMetric, Vector},
};

/// A position in an image, scaled so that the longer side spans 0.0 to 1.0.
///
/// Both axes use the same scale, so one pixel is the same distance across and down.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Position {
    /// The horizontal position, from 0.0 (left).
    pub(crate) x: f64,
    /// The vertical position, from 0.0 (top).
    pub(crate) y: f64,
}

impl Position {
    /// Creates a position from its horizontal and vertical values.
    ///
    /// # Arguments
    /// * `x` - The horizontal position.
    /// * `y` - The vertical position.
    ///
    /// # Returns
    /// A position with the given `x` and `y` values.
    #[inline]
    pub(crate) const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    /// Creates the position of the center of a pixel.
    ///
    /// # Arguments
    /// * `x` - The x-coordinate of the pixel.
    /// * `y` - The y-coordinate of the pixel.
    /// * `size` - The size of the image, with at least one pixel.
    ///
    /// # Returns
    /// The position of the center of the pixel.
    #[inline]
    pub(crate) fn of_pixel(x: u32, y: u32, size: Size) -> Self {
        let pixel = Self::pixel_length_of(size);
        Self::new((f64::from(x) + 0.5) * pixel, (f64::from(y) + 0.5) * pixel)
    }

    /// Computes the length of one pixel.
    ///
    /// # Arguments
    /// * `size` - The size of the image, with at least one pixel.
    ///
    /// # Returns
    /// The distance between the centers of two adjacent pixels.
    #[inline]
    pub(crate) fn pixel_length_of(size: Size) -> f64 {
        1.0 / f64::from(size.width.max(size.height))
    }

    /// Computes the length of one segment when `count` square segments tile an image.
    ///
    /// # Arguments
    /// * `size` - The size of the image, with at least one pixel.
    /// * `count` - The number of segments, at least one.
    ///
    /// # Returns
    /// The distance between the centers of adjacent segments.
    #[inline]
    pub(crate) fn segment_length_of(size: Size, count: usize) -> f64 {
        let pixels_per_segment = size.pixel_count() as f64 / count as f64;
        let pixels_per_side = pixels_per_segment.sqrt();
        pixels_per_side * Self::pixel_length_of(size)
    }

    /// Measures the distance to another position.
    ///
    /// # Arguments
    /// * `other` - The position to measure the distance to.
    /// * `metric` - The metric for the distance.
    ///
    /// # Returns
    /// The distance between the two positions.
    #[inline]
    pub(crate) fn distance(self, other: Self, metric: DistanceMetric) -> f64 {
        Vector([self.x, self.y]).distance(Vector([other.x, other.y]), metric)
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;
    use crate::assert_approx_eq;

    #[rstest]
    #[case::origin((0, 0), Position::new(0.125, 0.125))]
    #[case::last_x((3, 0), Position::new(0.875, 0.125))]
    #[case::second_y((0, 1), Position::new(0.125, 0.375))]
    fn test_of_pixel(#[case] pixel: (u32, u32), #[case] expected: Position) {
        // Arrange
        let (x, y) = pixel;

        // Act
        let actual = Position::of_pixel(x, y, Size::new(4, 2));

        // Assert
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_of_pixel_uses_one_scale_for_both_axes() {
        // Arrange: the image is 4 pixels wide and 2 high, so both axes are divided by 4.
        let size = Size::new(4, 2);

        // Act
        let right = Position::of_pixel(1, 0, size);
        let below = Position::of_pixel(0, 1, size);

        // Assert
        let origin = Position::of_pixel(0, 0, size);
        assert_eq!(right.x - origin.x, below.y - origin.y);
    }

    #[rstest]
    #[case::landscape(Size::new(4, 2))]
    #[case::portrait(Size::new(2, 4))]
    fn test_pixel_length_of(#[case] size: Size) {
        // Act
        let actual = Position::pixel_length_of(size);

        // Assert: one pixel of the longer side.
        assert_eq!(actual, 0.25);
    }

    #[test]
    fn test_segment_length_of() {
        // Act: two segments of 2x2 pixels in a 4x2 image.
        let actual = Position::segment_length_of(Size::new(4, 2), 2);

        // Assert: two pixels of 0.25 each.
        assert_eq!(actual, 0.5);
    }

    #[test]
    fn test_distance() {
        // Act
        let actual = Position::new(0.0, 0.0)
            .distance(Position::new(0.3, 0.4), DistanceMetric::SquaredEuclidean);

        // Assert
        assert_approx_eq!(actual, 0.25);
    }
}
