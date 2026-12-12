use crate::next::{
    image::Size,
    math::{DistanceMetric, Vector},
};

/// A position in an image, normalized so that the longer side spans 0.0 to 1.0.
///
/// Both axes use the same scale, unlike coordinates normalized per axis, so one pixel is the same
/// distance across and down.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct NormalizedPosition {
    /// The horizontal position, from 0.0 (left).
    pub(crate) x: f64,
    /// The vertical position, from 0.0 (top).
    pub(crate) y: f64,
}

impl NormalizedPosition {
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
        let pixel = Self::pixel_length(size);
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
    pub(crate) fn pixel_length(size: Size) -> f64 {
        1.0 / f64::from(size.width.max(size.height))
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
    #[case::origin((0, 0), NormalizedPosition::new(0.125, 0.125))]
    #[case::last_x((3, 0), NormalizedPosition::new(0.875, 0.125))]
    #[case::second_y((0, 1), NormalizedPosition::new(0.125, 0.375))]
    fn test_of_pixel(#[case] pixel: (u32, u32), #[case] expected: NormalizedPosition) {
        // Arrange
        let (x, y) = pixel;

        // Act
        let actual = NormalizedPosition::of_pixel(x, y, Size::new(4, 2));

        // Assert
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_of_pixel_uses_one_scale_for_both_axes() {
        // Arrange: the image is 4 pixels wide and 2 high, so both axes are divided by 4.
        let size = Size::new(4, 2);

        // Act
        let right = NormalizedPosition::of_pixel(1, 0, size);
        let below = NormalizedPosition::of_pixel(0, 1, size);

        // Assert
        let origin = NormalizedPosition::of_pixel(0, 0, size);
        assert_eq!(right.x - origin.x, below.y - origin.y);
    }

    #[rstest]
    #[case::landscape(Size::new(4, 2))]
    #[case::portrait(Size::new(2, 4))]
    fn test_pixel_length(#[case] size: Size) {
        // Act
        let actual = NormalizedPosition::pixel_length(size);

        // Assert: one pixel of the longer side.
        assert_eq!(actual, 0.25);
    }

    #[test]
    fn test_distance() {
        // Act
        let actual = NormalizedPosition::new(0.0, 0.0).distance(
            NormalizedPosition::new(0.3, 0.4),
            DistanceMetric::SquaredEuclidean,
        );

        // Assert
        assert_approx_eq!(actual, 0.25);
    }
}
