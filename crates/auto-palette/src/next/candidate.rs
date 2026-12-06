use crate::next::{color::Color, extraction::Group, image::Scaling};

/// A color extracted from an image, with where it is and how much of the image it covers.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Candidate {
    /// The color that stands for an area of similar colors in the image.
    color: Color,
    /// A pixel near the center of the area of the color, as (x, y) from the top left.
    position: (u32, u32),
    /// The number of pixels that the candidate covers, weighted by their opacity.
    weight: f64,
    /// How much the candidate stands out, from 0.0 to 1.0.
    saliency: f64,
}

impl Candidate {
    /// Creates a candidate.
    ///
    /// # Arguments
    /// * `color` - The color that stands for an area of similar colors in the image.
    /// * `position` - A pixel near the center of the area of the color, as (x, y) from the top
    ///   left.
    /// * `weight` - The number of pixels that the candidate covers, weighted by their opacity.
    /// * `saliency` - How much the candidate stands out, from 0.0 to 1.0.
    ///
    /// # Returns
    /// A candidate of the given parts.
    #[inline]
    pub(crate) const fn new(
        color: Color,
        position: (u32, u32),
        weight: f64,
        saliency: f64,
    ) -> Self {
        Self {
            color,
            position,
            weight,
            saliency,
        }
    }

    /// Places a group of a prepared image in the original image.
    ///
    /// # Arguments
    /// * `group` - The group, with its anchor in the prepared image and its weight in original pixels.
    /// * `scaling` - How the original image was scaled down into the prepared image.
    ///
    /// # Returns
    /// A candidate of the group at the original pixel at the center of the cell of its anchor.
    pub(crate) fn of_group(group: Group, scaling: Scaling) -> Self {
        let (x, y) = group.anchor();
        let position = scaling.locate_center(x, y);
        Self::new(group.color(), position, group.weight(), group.saliency())
    }

    /// Returns the color.
    ///
    /// # Returns
    /// The color that stands for an area of similar colors in the image.
    #[inline]
    pub(crate) const fn color(self) -> Color {
        self.color
    }

    /// Returns the position.
    ///
    /// # Returns
    /// A pixel near the center of the area of the color, as (x, y) from the top left.
    #[inline]
    pub(crate) const fn position(self) -> (u32, u32) {
        self.position
    }

    /// Returns the weight.
    ///
    /// # Returns
    /// The number of pixels that the candidate covers, weighted by their opacity.
    #[inline]
    pub(crate) const fn weight(self) -> f64 {
        self.weight
    }

    /// Returns the saliency.
    ///
    /// # Returns
    /// How much the candidate stands out, from 0.0 to 1.0.
    #[inline]
    pub(crate) const fn saliency(self) -> f64 {
        self.saliency
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::next::image::Size;

    #[test]
    fn test_new() {
        // Act
        let actual = Candidate::new(Color::BLACK, (3, 4), 12.5, 0.5);

        // Assert
        assert_eq!(actual.color().to_oklab().l, 0.0);
        assert_eq!(actual.position(), (3, 4));
        assert_eq!(actual.weight(), 12.5);
        assert_eq!(actual.saliency(), 0.5);
    }

    #[test]
    fn test_of_group_keeps_color_weight_and_saliency() {
        // Arrange: the weight already counts original pixels.
        let group = Group::new(Color::BLACK, (3, 1), 6.0, 0.75);
        let scaling = Scaling::new(Size::new(8, 4), Size::new(4, 2));

        // Act
        let actual = Candidate::of_group(group, scaling);

        // Assert
        assert_eq!(actual.color().to_oklab().l, 0.0);
        assert_eq!(actual.weight(), 6.0);
        assert_eq!(actual.saliency(), 0.75);
    }

    #[test]
    fn test_of_group_places_anchor_at_center_of_cell() {
        // Arrange: the anchor (3, 1) covers the original pixels (6..8, 2..4).
        let group = Group::new(Color::BLACK, (3, 1), 1.0, 0.5);
        let scaling = Scaling::new(Size::new(8, 4), Size::new(4, 2));

        // Act
        let actual = Candidate::of_group(group, scaling);

        // Assert
        assert_eq!(actual.position(), (7, 3));
    }
}
