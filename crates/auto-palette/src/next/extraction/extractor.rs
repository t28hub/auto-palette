use super::{
    estimation::Estimation,
    group::Group,
    grouping::Grouping,
    saliency::Saliency,
    segment::{Segment, summarize_segments},
    segmentation::{SegmentationAlgorithm, Segmenter},
};
use crate::next::{
    color::{AlphaColor, Color},
    image::{ImageBuf, Scaling},
};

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
}

impl Extractor {
    /// Extracts the prominent colors of a prepared image.
    ///
    /// # Arguments
    /// * `image` - The prepared image.
    /// * `scaling` - How the original image was scaled down into `image`.
    ///
    /// # Returns
    /// The groups of `image` in a fixed order, with anchors in `image` and weights in original
    /// pixels, or none if `image` has no opaque pixels.
    pub(crate) fn extract(
        &self,
        image: &ImageBuf<AlphaColor<Color>>,
        scaling: Scaling,
    ) -> Vec<Group> {
        let segments = self.split_into_segments(image, scaling);
        let scores = self.saliency.score(&segments);
        self.grouping.group(&segments, &scores)
    }

    /// Splits a prepared image into segments and summarizes each.
    ///
    /// # Arguments
    /// * `image` - The prepared image.
    /// * `scaling` - How the original image was scaled down into `image`.
    ///
    /// # Returns
    /// The segments of `image`, or no segments if `image` has no opaque pixels.
    fn split_into_segments(
        &self,
        image: &ImageBuf<AlphaColor<Color>>,
        scaling: Scaling,
    ) -> Vec<Segment> {
        if image.pixels().iter().all(AlphaColor::is_transparent) {
            return Vec::new();
        }
        let labels = self.segmentation.label(image);
        summarize_segments(image, scaling, &labels, self.estimation)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::next::{
        extraction::test_helpers::{self, BLACK, WHITE},
        image::Size,
    };

    /// Splits an image that was not scaled down into segments.
    ///
    /// # Arguments
    /// * `image` - The image, the same size as the original.
    ///
    /// # Returns
    /// The segments of `image`.
    fn split_unscaled(image: &ImageBuf<AlphaColor<Color>>) -> Vec<Segment> {
        let scaling = Scaling::new(image.size(), image.size());
        Extractor::default().split_into_segments(image, scaling)
    }

    #[test]
    fn test_extract_groups_colors() {
        // Arrange
        let image = test_helpers::image(&[[Some(BLACK), Some(WHITE)]]);
        let scaling = Scaling::new(image.size(), image.size());

        // Act
        let actual = Extractor::default().extract(&image, scaling);

        // Assert
        assert_eq!(actual.len(), 2);
    }

    #[test]
    fn test_split_into_segments_single_pixel() {
        // Arrange
        let image = test_helpers::image(&[[Some(BLACK)]]);

        // Act
        let actual = split_unscaled(&image);

        // Assert
        assert_eq!(actual.len(), 1);
    }

    #[test]
    fn test_split_into_segments_two_pixels() {
        // Arrange
        let image = test_helpers::image(&[[Some(BLACK), Some(WHITE)]]);

        // Act
        let actual = split_unscaled(&image);

        // Assert
        assert_eq!(actual.len(), 2);
    }

    #[test]
    fn test_split_into_segments_ignores_transparent_pixels() {
        // Arrange
        let image = test_helpers::image(&[[Some(BLACK), None]]);

        // Act
        let actual = split_unscaled(&image);

        // Assert
        assert_eq!(actual.len(), 1);
    }

    #[test]
    fn test_split_into_segments_transparent_image() {
        // Arrange
        let image = test_helpers::image(&[[None, None]]);

        // Act
        let actual = split_unscaled(&image);

        // Assert
        assert!(actual.is_empty());
    }

    #[test]
    fn test_split_into_segments_empty() {
        // Arrange
        let image = ImageBuf::new(Size::new(0, 0), Vec::new());

        // Act
        let actual = split_unscaled(&image);

        // Assert
        assert!(actual.is_empty());
    }
}
