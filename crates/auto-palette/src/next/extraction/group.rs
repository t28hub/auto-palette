use crate::next::color::Color;

/// Segments of similar colors in a prepared image, summarized as one color.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Group {
    /// The color of the medoid segment, which stands for every segment of the group.
    color: Color,
    /// The anchor of the segment that gives the color, as (x, y) from the top left: a pixel of that
    /// color near its center.
    anchor: (u32, u32),
    /// The number of original pixels that the segments stand for, weighted by their opacity.
    weight: f64,
    /// How much the group stands out, from 0.0 to 1.0.
    saliency: f64,
}

impl Group {
    /// Creates a group.
    ///
    /// # Arguments
    /// * `color` - The color of the medoid segment, which stands for every segment of the group.
    /// * `anchor` - The anchor of the segment that gives the color, as (x, y) from the top left.
    /// * `weight` - The number of original pixels that the segments stand for, weighted by their
    ///   opacity.
    /// * `saliency` - How much the group stands out, from 0.0 to 1.0.
    ///
    /// # Returns
    /// A group of the given parts.
    #[inline]
    pub(crate) const fn new(color: Color, anchor: (u32, u32), weight: f64, saliency: f64) -> Self {
        Self {
            color,
            anchor,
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

    /// Returns the anchor.
    ///
    /// # Returns
    /// The anchor of the segment that gives the color, as (x, y) from the top left.
    #[inline]
    pub(crate) const fn anchor(self) -> (u32, u32) {
        self.anchor
    }

    /// Returns the weight.
    ///
    /// # Returns
    /// The number of original pixels that the segments stand for, weighted by their opacity.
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

    #[test]
    fn test_new() {
        // Act
        let actual = Group::new(Color::BLACK, (2, 3), 0.25, 0.5);

        // Assert
        assert_eq!(actual.color().to_oklab().l, 0.0);
        assert_eq!(actual.anchor(), (2, 3));
        assert_eq!(actual.weight(), 0.25);
        assert_eq!(actual.saliency(), 0.5);
    }
}
