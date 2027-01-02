use crate::next::{color::Color, image::Position};

/// A color of the image, with where it is and how much it matters.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ExtractedColor {
    /// The color that stands for an area of similar colors.
    color: Color,
    /// A pixel well inside the area of the color, in the original image.
    position: Position,
    /// The number of original pixels of the color, weighted by their opacity.
    weight: f64,
    /// How much the color stands out, from 0.0 to 1.0.
    saliency: f64,
}

impl ExtractedColor {
    /// Creates an extracted color.
    ///
    /// # Arguments
    /// * `color` - The color that stands for an area of similar colors.
    /// * `position` - A pixel well inside the area of the color, in the original image.
    /// * `weight` - The number of original pixels of the color, weighted by their opacity.
    /// * `saliency` - How much the color stands out, from 0.0 to 1.0.
    ///
    /// # Returns
    /// An extracted color of the given parts.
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
    /// The color that stands for an area of similar colors.
    #[inline]
    pub(crate) const fn color(self) -> Color {
        self.color
    }

    /// Returns the position.
    ///
    /// # Returns
    /// A pixel well inside the area of the color, in the original image.
    #[inline]
    pub(crate) const fn position(self) -> Position {
        self.position
    }

    /// Returns the weight.
    ///
    /// # Returns
    /// The number of original pixels of the color, weighted by their opacity.
    #[inline]
    pub(crate) const fn weight(self) -> f64 {
        self.weight
    }

    /// Returns the saliency.
    ///
    /// # Returns
    /// How much the color stands out, from 0.0 to 1.0.
    #[inline]
    pub(crate) const fn saliency(self) -> f64 {
        self.saliency
    }
}
