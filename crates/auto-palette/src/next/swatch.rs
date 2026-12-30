use crate::next::{color::Color, image::Position};

/// A color of a palette, with where it is in the image and how much of the image it covers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Swatch {
    /// The color that stands for an area of similar colors in the image.
    color: Color,
    /// A pixel well inside the area of the color.
    position: Position,
    /// The share of the image that the color stands for, among the swatches returned together.
    ratio: f64,
}

impl Swatch {
    /// Creates a swatch.
    ///
    /// # Arguments
    /// * `color` - The color that stands for an area of similar colors in the image.
    /// * `position` - A pixel well inside the area of the color.
    /// * `ratio` - The share of the image, among the swatches returned together.
    ///
    /// # Returns
    /// A swatch of the given parts.
    #[inline]
    pub(crate) const fn new(color: Color, position: Position, ratio: f64) -> Self {
        Self {
            color,
            position,
            ratio,
        }
    }

    /// Returns the color that stands for an area of similar colors in the image.
    ///
    /// # Returns
    /// The color, estimated from the pixels of the area.
    #[inline]
    #[must_use]
    pub const fn color(&self) -> Color {
        self.color
    }

    /// Returns where the color is in the image.
    ///
    /// In a scaled-down image, the pixel can be transparent or have another color.
    ///
    /// # Returns
    /// The pixel farthest inside the area of the color, or one near it in a scaled-down image.
    #[inline]
    #[must_use]
    pub const fn position(&self) -> Position {
        self.position
    }

    /// Returns the share of the image that the color stands for.
    ///
    /// Transparent pixels are ignored and not counted, and other pixels count by their opacity.
    ///
    /// # Returns
    /// The share from 0.0 to 1.0, adding up to 1.0 over the swatches returned together.
    #[inline]
    #[must_use]
    pub const fn ratio(&self) -> f64 {
        self.ratio
    }
}

/// A swatch with its scores.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ScoredSwatch {
    /// The swatch.
    pub(crate) swatch: Swatch,
    /// How much the swatch stands out, from 0.0 to 1.0.
    pub(crate) saliency: f64,
    /// How well the swatch meets the mood, from 0.0 to 1.0.
    pub(crate) degree: f64,
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;
    use crate::next::testing::color::{BLACK, WHITE};

    #[test]
    fn test_new() {
        // Act
        let actual = Swatch::new(BLACK, Position::new(3, 4), 0.25);

        // Assert
        assert_eq!(actual.color(), BLACK);
        assert_eq!(actual.position(), Position::new(3, 4));
        assert_eq!(actual.ratio(), 0.25);
    }

    #[test]
    fn test_eq_matches_swatches_with_same_values() {
        // Arrange
        let first = Swatch::new(BLACK, Position::new(3, 4), 0.25);
        let second = Swatch::new(BLACK, Position::new(3, 4), 0.25);

        // Assert
        assert_eq!(first, second);
    }

    #[rstest]
    #[case::color(Swatch::new(WHITE, Position::new(3, 4), 0.25))]
    #[case::position(Swatch::new(BLACK, Position::new(4, 3), 0.25))]
    #[case::ratio(Swatch::new(BLACK, Position::new(3, 4), 0.5))]
    fn test_eq_distinguishes_swatches_with_one_different_value(#[case] other: Swatch) {
        // Arrange
        let swatch = Swatch::new(BLACK, Position::new(3, 4), 0.25);

        // Assert
        assert_ne!(swatch, other);
    }
}
