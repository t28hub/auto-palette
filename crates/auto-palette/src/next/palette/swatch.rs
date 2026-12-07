use crate::next::color::Color;

/// A color of a palette, with where it is in the image and how much of the image it covers.
#[derive(Debug, Clone, Copy)]
pub struct Swatch {
    /// The color that stands for an area of similar colors in the image.
    color: Color,
    /// A pixel near the center of the area of the color, as (x, y) from the top left.
    position: (u32, u32),
    /// The share of the image that the color stands for, among the swatches returned together.
    ratio: f64,
}

impl Swatch {
    /// Creates a swatch.
    ///
    /// # Arguments
    /// * `color` - The color that stands for an area of similar colors in the image.
    /// * `position` - A pixel near the center of the area of the color, as (x, y) from the top
    ///   left.
    /// * `ratio` - The share of the image that the color stands for, among the swatches returned
    ///   together.
    ///
    /// # Returns
    /// A swatch of the given parts.
    #[inline]
    pub(crate) const fn new(color: Color, position: (u32, u32), ratio: f64) -> Self {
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
    /// In a scaled-down image, the pixel can have another color at the edge of a thin shape.
    ///
    /// # Returns
    /// A pixel near the center of the area of the color, as (x, y) from the top left.
    #[inline]
    #[must_use]
    pub const fn position(&self) -> (u32, u32) {
        self.position
    }

    /// Returns the share of the image that the color stands for.
    ///
    /// Transparent pixels are ignored and not counted, and other pixels count by their opacity.
    ///
    /// # Returns
    /// The share from 0.0 to 1.0, with the ratios of the swatches returned together adding up to
    /// 1.0.
    #[inline]
    #[must_use]
    pub const fn ratio(&self) -> f64 {
        self.ratio
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new() {
        // Act
        let actual = Swatch::new(Color::BLACK, (3, 4), 0.25);

        // Assert
        assert_eq!(actual.color().to_hex_string(), "#000000");
        assert_eq!(actual.position(), (3, 4));
        assert_eq!(actual.ratio(), 0.25);
    }
}
