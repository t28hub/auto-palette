use super::{
    estimation::Estimation,
    grouping::Grouping,
    placement::Placement,
    saliency::Saliency,
    segment::summarize_segments,
    segmentation::SegmentationAlgorithm,
};
use crate::next::{
    color::{AlphaColor, Color},
    image::{ImageBuf, Position, Scaling},
};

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

/// Extracts the prominent colors of a prepared image.
#[derive(Debug, Clone, Default)]
pub(crate) struct Extractor {
    /// Splits the prepared image into segments.
    segmentation: SegmentationAlgorithm,
    /// Chooses the color of each segment from its pixels.
    estimation: Estimation,
    /// Scores how much each segment stands out.
    saliency: Saliency,
    /// Groups segments of similar colors.
    grouping: Grouping,
    /// Places each group at a pixel of its color.
    placement: Placement,
}

impl Extractor {
    /// Sets the segmentation algorithm.
    ///
    /// # Arguments
    /// * `segmentation` - The algorithm that splits the prepared image into segments.
    ///
    /// # Returns
    /// The extractor with `segmentation`.
    pub(crate) fn with_segmentation(self, segmentation: SegmentationAlgorithm) -> Self {
        Self {
            segmentation,
            ..self
        }
    }

    /// Extracts the prominent colors of a prepared image.
    ///
    /// # Arguments
    /// * `image` - The prepared image.
    /// * `scaling` - How the original image was scaled down into `image`.
    ///
    /// # Returns
    /// The colors of `image` in a fixed order, or none if `image` is fully transparent.
    pub(crate) fn extract(
        &self,
        image: &ImageBuf<AlphaColor<Color>>,
        scaling: Scaling,
    ) -> Vec<ExtractedColor> {
        if image.pixels().iter().all(AlphaColor::is_transparent) {
            return Vec::new();
        }

        let labels = self.segmentation.label(image);
        let segments = summarize_segments(image, scaling, &labels, self.estimation);
        let scores = self.saliency.score(&segments);
        let groups = self.grouping.group(&segments, &scores);
        let positions = self.placement.place(image, scaling, &labels, &groups);
        groups
            .iter()
            .zip(positions)
            .map(|(group, position)| {
                ExtractedColor::new(group.color(), position, group.weight(), group.saliency())
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::next::{
        image::Size,
        testing::{
            color::{BLACK, WHITE},
            extraction::image,
        },
    };

    /// Extracts the colors of an image that was not scaled down.
    ///
    /// # Arguments
    /// * `image` - The image, the same size as the original.
    ///
    /// # Returns
    /// The colors of `image`.
    fn extract_unscaled(image: &ImageBuf<AlphaColor<Color>>) -> Vec<ExtractedColor> {
        let scaling = Scaling::new(image.size(), image.size());
        Extractor::default().extract(image, scaling)
    }

    #[test]
    fn test_extract_single_pixel() {
        // Arrange
        let image = image(&[[Some(BLACK)]]);

        // Act
        let actual = extract_unscaled(&image);

        // Assert
        assert_eq!(actual.len(), 1);
    }

    #[test]
    fn test_extract_two_colors() {
        // Arrange
        let image = image(&[[Some(BLACK), Some(WHITE)]]);

        // Act
        let actual = extract_unscaled(&image);

        // Assert
        assert_eq!(actual.len(), 2);
    }

    #[test]
    fn test_extract_weighs_color() {
        // Arrange
        let image = image(&[[Some(BLACK), Some(BLACK)]]);

        // Act
        let actual = extract_unscaled(&image);

        // Assert
        assert_eq!(actual[0].weight(), 2.0);
    }

    #[test]
    fn test_extract_places_colors_in_original() {
        // Arrange
        // 3x1 into 2x1 puts the original pixel 2 in the second pixel.
        let image = image(&[[Some(BLACK), Some(WHITE)]]);
        let scaling = Scaling::new(Size::new(3, 1), image.size());

        // Act
        let actual = Extractor::default().extract(&image, scaling);

        // Assert
        assert_eq!(actual[1].position(), Position::new(2, 0));
    }

    #[test]
    fn test_extract_ignores_transparent_pixels() {
        // Arrange
        let image = image(&[[Some(BLACK), None]]);

        // Act
        let actual = extract_unscaled(&image);

        // Assert
        assert_eq!(actual.len(), 1);
    }

    #[test]
    fn test_extract_transparent_image() {
        // Arrange
        let image = image(&[[None, None]]);

        // Act
        let actual = extract_unscaled(&image);

        // Assert
        assert!(actual.is_empty());
    }

    #[test]
    fn test_extract_empty() {
        // Arrange
        let image = ImageBuf::new(Size::new(0, 0), Vec::new());

        // Act
        let actual = extract_unscaled(&image);

        // Assert
        assert!(actual.is_empty());
    }
}
