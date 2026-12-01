use crate::next::color::Color;

/// A color that may go into a palette, with how much of the image it covers.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Candidate {
    /// The color of the candidate.
    color: Color,
    /// How much of the image the candidate covers.
    weight: f64,
    /// How much the candidate stands out, from 0.0 to 1.0.
    saliency: f64,
}

impl Candidate {
    /// Creates a candidate.
    ///
    /// # Arguments
    /// * `color` - The color of the candidate.
    /// * `weight` - How much of the image the candidate covers.
    /// * `saliency` - How much the candidate stands out, from 0.0 to 1.0.
    ///
    /// # Returns
    /// A candidate of the given parts.
    #[inline]
    pub(crate) const fn new(color: Color, weight: f64, saliency: f64) -> Self {
        Self {
            color,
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

    /// Returns the weight.
    ///
    /// # Returns
    /// How much of the image the candidate covers.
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
        let actual = Candidate::new(Color::BLACK, 0.25, 0.5);

        // Assert
        assert_eq!(actual.color().to_oklab().l, 0.0);
        assert_eq!(actual.weight(), 0.25);
        assert_eq!(actual.saliency(), 0.5);
    }
}
