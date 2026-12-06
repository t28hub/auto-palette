use std::num::NonZeroU32;

use super::{
    cell::Cells,
    estimation::Estimation,
    group::Group,
    grouping::Grouping,
    preprocessing::Preprocessor,
    saliency::Saliency,
    segment::{Segment, summarize_segments},
    segmentation::{SegmentationAlgorithm, Segmenter},
};
use crate::next::{
    ImageRef,
    candidate::Candidate,
    color::{AlphaColor, Color},
    image::ImageBuf,
};

/// Extracts the prominent colors of an image.
#[derive(Debug, Clone, Default)]
pub(crate) struct Extractor {
    /// Prepares the image for extraction.
    preprocessor: Preprocessor,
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
    /// Sets the largest number of pixels to extract colors from.
    ///
    /// # Arguments
    /// * `max_pixels` - The largest number of pixels. Larger images are scaled down.
    ///
    /// # Returns
    /// The extractor with `max_pixels`.
    pub(crate) fn max_pixels(mut self, max_pixels: NonZeroU32) -> Self {
        self.preprocessor = self.preprocessor.max_pixels(max_pixels);
        self
    }

    /// Extracts the prominent colors of an image.
    ///
    /// # Arguments
    /// * `image` - The image to extract colors from.
    ///
    /// # Returns
    /// The candidates of `image` in a fixed order, none if `image` has no opaque pixels.
    pub(crate) fn extract(&self, image: &ImageRef<'_>) -> Vec<Candidate> {
        let prepared = self.preprocessor.preprocess(image);
        let cells = Cells::new(image.size(), prepared.size());
        let segments = self.split_into_segments(&prepared, cells);
        let scores = self.saliency.score(&segments);
        let groups = self.grouping.group(&segments, &scores);
        place_in_original(&groups, cells)
    }

    /// Splits a prepared image into segments and summarizes each.
    ///
    /// # Arguments
    /// * `image` - The prepared image.
    /// * `cells` - The cells of original pixels that the pixels of `image` stand for.
    ///
    /// # Returns
    /// The segments of `image`, or no segments if `image` has no opaque pixels.
    fn split_into_segments(
        &self,
        image: &ImageBuf<AlphaColor<Color>>,
        cells: Cells,
    ) -> Vec<Segment> {
        if image.pixels().iter().all(AlphaColor::is_transparent) {
            return Vec::new();
        }
        let labels = self.segmentation.label(image);
        summarize_segments(image, cells, &labels, self.estimation)
    }
}

/// Places the groups of a prepared image in the original image as candidates.
///
/// # Arguments
/// * `groups` - The groups of the prepared image.
/// * `cells` - The cells of original pixels that the pixels of the prepared image stand for.
///
/// # Returns
/// One candidate for each group, in the same order, at the original pixel at the center of the
/// cell of its anchor.
fn place_in_original(groups: &[Group], cells: Cells) -> Vec<Candidate> {
    groups
        .iter()
        .map(|group| {
            let (column, row) = group.anchor();
            let position = cells.find_center(column, row);
            Candidate::new(group.color(), position, group.weight(), group.saliency())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::next::{
        extraction::test_helpers::{BLACK, WHITE},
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
        let cells = Cells::new(image.size(), image.size());
        Extractor::default().split_into_segments(image, cells)
    }

    #[test]
    fn test_split_into_segments_single_pixel() {
        // Arrange
        let image = ImageBuf::new(Size::new(1, 1), vec![AlphaColor::opaque(Color::BLACK)]);

        // Act
        let actual = split_unscaled(&image);

        // Assert
        assert_eq!(actual.len(), 1);
    }

    #[test]
    fn test_split_into_segments_two_pixels() {
        // Arrange
        let image = ImageBuf::new(
            Size::new(2, 1),
            vec![AlphaColor::opaque(Color::BLACK), AlphaColor::opaque(WHITE)],
        );

        // Act
        let actual = split_unscaled(&image);

        // Assert
        assert_eq!(actual.len(), 2);
    }

    #[test]
    fn test_split_into_segments_ignores_transparent_pixels() {
        // Arrange
        let image = ImageBuf::new(
            Size::new(2, 1),
            vec![
                AlphaColor::opaque(Color::BLACK),
                AlphaColor::transparent(Color::BLACK),
            ],
        );

        // Act
        let actual = split_unscaled(&image);

        // Assert
        assert_eq!(actual.len(), 1);
    }

    #[test]
    fn test_split_into_segments_transparent_image() {
        // Arrange
        let image = ImageBuf::new(
            Size::new(2, 1),
            vec![AlphaColor::transparent(Color::BLACK); 2],
        );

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

    #[test]
    fn test_extract_groups_colors_into_candidates() {
        // Arrange
        let pixels = [0, 0, 0, 255, 255, 255];
        let image = ImageRef::from_rgb8(&pixels, 2, 1).unwrap();

        // Act
        let actual = Extractor::default().extract(&image);

        // Assert
        assert_eq!(actual.len(), 2);
    }

    #[test]
    fn test_extract_position_scaled_by_fraction() {
        // Arrange: a transparent 257x256 image but for an opaque white column 2.
        let (width, height) = (257, 256);
        let mut pixels = vec![0; width * height * 4];
        for row in pixels.chunks_exact_mut(width * 4) {
            row[8..12].copy_from_slice(&[255, 255, 255, 255]);
        }
        let image = ImageRef::from_rgba8(&pixels, width as u32, height as u32).unwrap();

        // Act
        let actual = Extractor::default().extract(&image);

        // Assert
        let (x, _) = actual[0].position();
        assert_eq!(x, 2);
    }

    #[test]
    fn test_extract_transparent_image() {
        // Arrange
        let pixels = [0; 8];
        let image = ImageRef::from_rgba8(&pixels, 2, 1).unwrap();

        // Act
        let actual = Extractor::default().extract(&image);

        // Assert
        assert!(actual.is_empty());
    }

    /// Creates groups of black at the left and white at the right of a 4x2 prepared image.
    fn black_and_white() -> [Group; 2] {
        [
            Group::new(BLACK, (0, 1), 2.0, 0.25),
            Group::new(WHITE, (3, 1), 6.0, 0.75),
        ]
    }

    #[test]
    fn test_place_in_original_keeps_color_weight_and_saliency() {
        // Arrange: the weights already count original pixels.
        let groups = black_and_white();

        // Act
        let actual = place_in_original(&groups, Cells::new(Size::new(8, 4), Size::new(4, 2)));

        // Assert
        assert_eq!(actual[1].color().to_hex_string(), "#ffffff");
        assert_eq!(actual[1].weight(), 6.0);
        assert_eq!(actual[1].saliency(), 0.75);
    }

    #[test]
    fn test_place_in_original_takes_center_of_anchor() {
        // Arrange: the anchors (0, 1) and (3, 1) cover the original pixels (0..2, 2..4) and (6..8, 2..4).
        let groups = black_and_white();

        // Act
        let actual = place_in_original(&groups, Cells::new(Size::new(8, 4), Size::new(4, 2)));

        // Assert
        let positions: Vec<(u32, u32)> = actual
            .iter()
            .map(|candidate| candidate.position())
            .collect();
        assert_eq!(positions, [(1, 3), (7, 3)]);
    }

    #[test]
    fn test_place_in_original_takes_pixel_in_cell() {
        // Arrange: 5 into 4 puts only the source column 2 in the prepared column 1.
        let groups = [Group::new(WHITE, (1, 0), 1.0, 0.5)];

        // Act
        let actual = place_in_original(&groups, Cells::new(Size::new(5, 1), Size::new(4, 1)));

        // Assert
        assert_eq!(actual[0].position(), (2, 0));
    }

    #[test]
    fn test_place_in_original_same_size() {
        // Arrange
        let groups = black_and_white();

        // Act
        let actual = place_in_original(&groups, Cells::new(Size::new(4, 2), Size::new(4, 2)));

        // Assert
        let positions: Vec<(u32, u32)> = actual
            .iter()
            .map(|candidate| candidate.position())
            .collect();
        assert_eq!(positions, [(0, 1), (3, 1)]);
    }
}
