use super::{
    Extraction,
    cell::find_center,
    estimation::Estimation,
    group::Group,
    grouping::Grouping,
    preprocessing::Preprocessor,
    saliency::Saliency,
    segmentation::{SegmentationAlgorithm, Segmenter, Segments},
};
use crate::next::{
    Error,
    ImageRef,
    candidate::Candidate,
    color::{AlphaColor, Color},
    image::{ImageBuf, Size},
};

/// Extracts the prominent colors of an image.
#[derive(Debug, Clone, Default)]
pub struct Extractor {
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
    /// Creates an extractor with the default options.
    ///
    /// # Returns
    /// An extractor with the default options.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Extracts the prominent colors of an image.
    ///
    /// # Arguments
    /// * `image` - The image to extract colors from, such as an [`ImageRef`] or an `image` crate
    ///   buffer (feature `image-0_25`).
    ///
    /// # Returns
    /// The result of extracting colors from `image`.
    ///
    /// # Errors
    /// Returns an error if `image` cannot be converted into an [`ImageRef`].
    pub fn extract<'a, I>(&self, image: I) -> Result<Extraction, Error>
    where
        I: TryInto<ImageRef<'a>>,
        Error: From<I::Error>,
    {
        let image = image.try_into()?;
        Ok(self.extract_image(&image))
    }

    /// The non-generic body of [`Self::extract`].
    ///
    /// # Arguments
    /// * `image` - The image to extract colors from.
    ///
    /// # Returns
    /// The result of extracting colors from `image`.
    fn extract_image(&self, image: &ImageRef<'_>) -> Extraction {
        let prepared = self.preprocessor.preprocess(image);
        let segments = self.split_into_segments(&prepared);
        let scores = self.saliency.score(segments.segments());
        let groups = self.grouping.group(segments.segments(), &scores);
        let candidates = place_in_original(&groups, image.size(), prepared.size());
        Extraction { candidates }
    }

    /// Splits a prepared image into segments and summarizes each.
    ///
    /// # Arguments
    /// * `image` - The prepared image.
    ///
    /// # Returns
    /// The segments of `image`, or no segments if `image` has no opaque pixels.
    fn split_into_segments(&self, image: &ImageBuf<AlphaColor<Color>>) -> Segments {
        if image.pixels().iter().all(AlphaColor::is_transparent) {
            return Segments::default();
        }
        let labels = self.segmentation.label(image);
        Segments::of_labels(image, &labels, self.estimation)
    }
}

/// Places the groups of a prepared image in the original image as candidates.
///
/// # Arguments
/// * `groups` - The groups of the prepared image.
/// * `original` - The size of the original image.
/// * `prepared` - The size of the prepared image.
///
/// # Returns
/// One candidate for each group, in the same order, in the pixels of the original image.
fn place_in_original(groups: &[Group], original: Size, prepared: Size) -> Vec<Candidate> {
    let pixels_per_weight = original.pixel_count() as f64 / prepared.pixel_count() as f64;
    groups
        .iter()
        .map(|group| {
            // The original pixel at the center of the cell of the anchor.
            let (column, row) = group.anchor();
            let position = (
                find_center(column, prepared.width, original.width),
                find_center(row, prepared.height, original.height),
            );
            let weight = group.weight() * pixels_per_weight;
            Candidate::new(group.color(), position, weight, group.saliency())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::next::extraction::test_helpers::{BLACK, WHITE};

    #[test]
    fn test_split_into_segments_single_pixel() {
        // Arrange
        let image = ImageBuf::new(Size::new(1, 1), vec![AlphaColor::opaque(Color::BLACK)]);

        // Act
        let actual = Extractor::new().split_into_segments(&image);

        // Assert
        assert_eq!(actual.segments().len(), 1);
    }

    #[test]
    fn test_split_into_segments_two_pixels() {
        // Arrange
        let image = ImageBuf::new(
            Size::new(2, 1),
            vec![AlphaColor::opaque(Color::BLACK), AlphaColor::opaque(WHITE)],
        );

        // Act
        let actual = Extractor::new().split_into_segments(&image);

        // Assert
        assert_eq!(actual.segments().len(), 2);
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
        let actual = Extractor::new().split_into_segments(&image);

        // Assert
        assert_eq!(actual.segments().len(), 1);
    }

    #[test]
    fn test_split_into_segments_transparent_image() {
        // Arrange
        let image = ImageBuf::new(
            Size::new(2, 1),
            vec![AlphaColor::transparent(Color::BLACK); 2],
        );

        // Act
        let actual = Extractor::new().split_into_segments(&image);

        // Assert
        assert!(actual.segments().is_empty());
    }

    #[test]
    fn test_split_into_segments_empty() {
        // Arrange
        let image = ImageBuf::new(Size::new(0, 0), Vec::new());

        // Act
        let actual = Extractor::new().split_into_segments(&image);

        // Assert
        assert!(actual.segments().is_empty());
    }

    #[test]
    fn test_extract_accepts_image_inputs() {
        // Assert: these compile.
        let _ = Extractor::extract::<ImageRef<'_>>;
        #[cfg(feature = "image-0_25")]
        {
            let _ = Extractor::extract::<&image::RgbaImage>;
            let _ = Extractor::extract::<&image::DynamicImage>;
        }
    }

    #[cfg(feature = "image-0_25")]
    #[test]
    fn test_extract_unsupported_pixel_format() {
        // Arrange
        let extractor = Extractor::new();
        let image = image::DynamicImage::new_luma16(1, 1);

        // Act
        let actual = extractor.extract(&image);

        // Assert
        assert_eq!(
            actual.unwrap_err().kind(),
            crate::next::ErrorKind::UnsupportedPixelFormat
        );
    }

    #[test]
    fn test_extract_groups_colors_into_candidates() {
        // Arrange
        let pixels = [0, 0, 0, 255, 255, 255];
        let image = ImageRef::from_rgb8(&pixels, 2, 1).unwrap();

        // Act
        let actual = Extractor::new().extract(image).unwrap();

        // Assert
        assert_eq!(actual.candidates.len(), 2);
    }

    #[test]
    fn test_extract_transparent_image() {
        // Arrange
        let pixels = [0; 8];
        let image = ImageRef::from_rgba8(&pixels, 2, 1).unwrap();

        // Act
        let actual = Extractor::new().extract(image).unwrap();

        // Assert
        assert!(actual.candidates.is_empty());
    }

    #[test]
    fn test_extract_places_color_on_its_pixel_when_scaled_by_fraction() {
        // Arrange: a transparent 257x256 image but for an opaque white column 2.
        let (width, height) = (257, 256);
        let mut pixels = vec![0; width * height * 4];
        for row in pixels.chunks_exact_mut(width * 4) {
            row[8..12].copy_from_slice(&[255, 255, 255, 255]);
        }
        let image = ImageRef::from_rgba8(&pixels, width as u32, height as u32).unwrap();

        // Act
        let actual = Extractor::new().extract(image).unwrap();

        // Assert
        let (x, _) = actual.candidates[0].position();
        assert_eq!(x, 2);
    }

    #[test]
    fn test_extractor_is_send_sync() {
        // Assert: users can share an extractor across threads.
        fn assert_bounds<T: Send + Sync>() {}
        assert_bounds::<Extractor>();
    }

    /// Creates groups of black at the left and white at the right of a 4x2 prepared image.
    fn black_and_white() -> [Group; 2] {
        [
            Group::new(BLACK, (0, 1), 2.0, 0.25),
            Group::new(WHITE, (3, 1), 6.0, 0.75),
        ]
    }

    #[test]
    fn test_place_in_original_scales_weight_to_original() {
        // Arrange: each prepared pixel stands for 4 original pixels.
        let groups = black_and_white();

        // Act
        let actual = place_in_original(&groups, Size::new(8, 4), Size::new(4, 2));

        // Assert
        let weights: Vec<f64> = actual.iter().map(|candidate| candidate.weight()).collect();
        assert_eq!(weights, [8.0, 24.0]);
    }

    #[test]
    fn test_place_in_original_keeps_color_and_saliency() {
        // Arrange
        let groups = black_and_white();

        // Act
        let actual = place_in_original(&groups, Size::new(8, 4), Size::new(4, 2));

        // Assert
        assert_eq!(actual[1].color().to_hex_string(), "#ffffff");
        assert_eq!(actual[1].saliency(), 0.75);
    }

    #[test]
    fn test_place_in_original_takes_center_of_anchor() {
        // Arrange: the anchors (0, 1) and (3, 1) cover the original pixels (0..2, 2..4) and (6..8, 2..4).
        let groups = black_and_white();

        // Act
        let actual = place_in_original(&groups, Size::new(8, 4), Size::new(4, 2));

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
        let actual = place_in_original(&groups, Size::new(5, 1), Size::new(4, 1));

        // Assert
        assert_eq!(actual[0].position(), (2, 0));
    }

    #[test]
    fn test_place_in_original_same_size() {
        // Arrange
        let groups = black_and_white();

        // Act
        let actual = place_in_original(&groups, Size::new(4, 2), Size::new(4, 2));

        // Assert
        let positions: Vec<(u32, u32)> = actual
            .iter()
            .map(|candidate| candidate.position())
            .collect();
        assert_eq!(positions, [(0, 1), (3, 1)]);
    }
}
