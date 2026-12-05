use crate::next::color::Color;

/// A color extracted from an image, with where it is and how much of the image it covers.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Candidate {
    /// The color of the candidate.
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
    /// * `color` - The color of the candidate.
    /// * `position` - A pixel near the center of the area of the color.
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

    /// Returns the color.
    ///
    /// # Returns
    /// The color of the candidate.
    #[inline]
    pub(crate) const fn color(self) -> Color {
        self.color
    }

    /// Returns the position.
    ///
    /// # Returns
    /// A pixel near the center of the area of the color, as (x, y) from the top left.
    #[inline]
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "read by the palette swatches, which come next")
    )]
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
}
