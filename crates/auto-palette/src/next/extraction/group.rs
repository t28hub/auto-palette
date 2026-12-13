use crate::next::{color::Color, image::Position};

/// Segments that people see as the same color, wherever they are in the image.
///
/// It stands for one color of the image: the color and position of its medoid segment, with the
/// position in the original image, the weight of all its segments, and their saliency averaged
/// by the weights.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Group {
    /// The color of the medoid segment, which stands for every segment of the group.
    color: Color,
    /// A pixel near the center of the medoid, in the original image.
    position: Position,
    /// The number of original pixels of the segments, weighted by their opacity.
    weight: f64,
    /// How much the group stands out, from 0.0 to 1.0.
    saliency: f64,
}

impl Group {
    /// Creates a group.
    ///
    /// # Arguments
    /// * `color` - The color of the medoid segment, which stands for every segment of the group.
    /// * `position` - A pixel near the center of the medoid, in the original image.
    /// * `weight` - The number of original pixels of the segments, weighted by their opacity.
    /// * `saliency` - How much the group stands out, from 0.0 to 1.0.
    ///
    /// # Returns
    /// A group of the given parts.
    #[inline]
    pub(crate) const fn new(color: Color, position: Position, weight: f64, saliency: f64) -> Self {
        Self {
            color,
            position,
            weight,
            saliency,
        }
    }

    /// Returns the color.
    ///
    /// # Returns
    /// The color of the medoid segment, which stands for every segment of the group.
    #[inline]
    pub(crate) const fn color(self) -> Color {
        self.color
    }

    /// Returns the position.
    ///
    /// # Returns
    /// A pixel near the center of the medoid, in the original image.
    #[inline]
    pub(crate) const fn position(self) -> Position {
        self.position
    }

    /// Returns the weight.
    ///
    /// # Returns
    /// The number of original pixels of the segments, weighted by their opacity.
    #[inline]
    pub(crate) const fn weight(self) -> f64 {
        self.weight
    }

    /// Returns the saliency.
    ///
    /// # Returns
    /// How much the group stands out, from 0.0 to 1.0.
    #[inline]
    pub(crate) const fn saliency(self) -> f64 {
        self.saliency
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::next::testing::color::BLACK;

    #[test]
    fn test_new() {
        // Act
        let actual = Group::new(BLACK, Position::new(2, 3), 0.25, 0.5);

        // Assert
        assert_eq!(actual.color().to_oklab().l, 0.0);
        assert_eq!(actual.position(), Position::new(2, 3));
        assert_eq!(actual.weight(), 0.25);
        assert_eq!(actual.saliency(), 0.5);
    }
}
