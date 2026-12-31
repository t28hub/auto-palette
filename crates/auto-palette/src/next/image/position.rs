use super::Size;
use crate::next::math::{DistanceMetric, Vector};

/// A position in an image, as the column and row of a pixel.
///
/// See [`Swatch`](crate::next::Swatch) for an example.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[non_exhaustive]
pub struct Position {
    /// The column, from 0 at the left.
    pub x: u32,
    /// The row, from 0 at the top.
    pub y: u32,
}

impl Position {
    /// Creates a position from a column and a row.
    ///
    /// # Arguments
    /// * `x` - The column, from 0 at the left.
    /// * `y` - The row, from 0 at the top.
    ///
    /// # Returns
    /// The position at column `x` and row `y`.
    #[inline]
    pub(crate) const fn new(x: u32, y: u32) -> Self {
        Self { x, y }
    }

    /// Normalizes the center of the pixel.
    ///
    /// # Arguments
    /// * `size` - The size of the image, with at least one pixel.
    ///
    /// # Returns
    /// The normalized position of the center of its pixel.
    ///
    /// # Panics
    /// Panics if the column or the row is at least the longer side of `size`.
    #[inline]
    pub(crate) fn normalize(self, size: Size) -> NormalizedPosition {
        let pixel = NormalizedPosition::pixel_length(size);
        let x = (f64::from(self.x) + 0.5) * pixel;
        let y = (f64::from(self.y) + 0.5) * pixel;
        NormalizedPosition::new(x, y)
    }
}

/// A position in an image, normalized so that the longer side spans 0.0 to 1.0.
///
/// Both axes use the same scale, unlike coordinates normalized per axis, so one pixel is the same
/// distance across and down.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct NormalizedPosition {
    /// The horizontal position, from 0.0 at the left.
    x: f64,
    /// The vertical position, from 0.0 at the top.
    y: f64,
}

impl NormalizedPosition {
    /// Creates a position from a horizontal and a vertical value.
    ///
    /// # Arguments
    /// * `x` - The horizontal position, from 0.0 at the left to 1.0.
    /// * `y` - The vertical position, from 0.0 at the top to 1.0.
    ///
    /// # Returns
    /// The position at `x` and `y`.
    ///
    /// # Panics
    /// Panics if `x` or `y` is outside 0.0 to 1.0.
    #[inline]
    pub(crate) const fn new(x: f64, y: f64) -> Self {
        assert!(
            0.0 <= x && x <= 1.0 && 0.0 <= y && y <= 1.0,
            "a normalized position needs values from 0.0 to 1.0"
        );
        Self { x, y }
    }

    /// Returns the horizontal position.
    ///
    /// # Returns
    /// The horizontal position, from 0.0 at the left.
    #[inline]
    pub(crate) const fn x(self) -> f64 {
        self.x
    }

    /// Returns the vertical position.
    ///
    /// # Returns
    /// The vertical position, from 0.0 at the top.
    #[inline]
    pub(crate) const fn y(self) -> f64 {
        self.y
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
    #[inline(always)]
    pub(crate) fn distance(self, other: Self, metric: DistanceMetric) -> f64 {
        Vector([self.x, self.y]).distance(Vector([other.x, other.y]), metric)
    }
}

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;
    use rstest::rstest;
    #[cfg(feature = "serde")]
    use serde_test::{Token, assert_ser_tokens};

    use super::*;

    #[rstest]
    #[case::origin(Position::new(0, 0), NormalizedPosition::new(0.125, 0.125))]
    #[case::last_x(Position::new(3, 0), NormalizedPosition::new(0.875, 0.125))]
    #[case::second_y(Position::new(0, 1), NormalizedPosition::new(0.125, 0.375))]
    #[case::one_scale(Position::new(1, 1), NormalizedPosition::new(0.375, 0.375))]
    fn test_normalize(#[case] position: Position, #[case] expected: NormalizedPosition) {
        // Act
        let actual = position.normalize(Size::new(4, 2));

        // Assert
        assert_eq!(actual, expected);
    }

    #[test]
    #[should_panic(expected = "a normalized position needs values from 0.0 to 1.0")]
    fn test_normalize_panics_past_longer_side() {
        // Act: column 4 of a 4x2 image.
        let _ = Position::new(4, 0).normalize(Size::new(4, 2));
    }

    #[test]
    fn test_new() {
        // Act
        let actual = NormalizedPosition::new(0.25, 0.75);

        // Assert
        assert_eq!(actual.x(), 0.25);
        assert_eq!(actual.y(), 0.75);
    }

    #[test]
    #[should_panic(expected = "a normalized position needs values from 0.0 to 1.0")]
    fn test_new_panics_on_value_out_of_range() {
        // Act
        let _ = NormalizedPosition::new(1.5, 0.5);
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
        assert_abs_diff_eq!(actual, 0.25, epsilon = 1e-6);
    }

    #[test]
    #[cfg(feature = "serde")]
    fn test_serialize() {
        // Arrange
        let position = Position::new(3, 4);

        // Assert
        assert_ser_tokens(
            &position,
            &[
                Token::Struct {
                    name: "Position",
                    len: 2,
                },
                Token::Str("x"),
                Token::U32(3),
                Token::Str("y"),
                Token::U32(4),
                Token::StructEnd,
            ],
        );
    }
}
