use std::num::NonZeroU32;

use crate::next::{
    Error,
    ImageRef,
    Segmentation,
    color::{AlphaColor, Color},
    extraction::{
        Estimation,
        Grouping,
        Placement,
        Preprocessor,
        Saliency,
        SegmentationAlgorithm,
        summarize_segments,
    },
    image::{ImageBuf, Scaling},
    palette::Palette,
    swatch::Swatch,
};

/// Extracts the [`Palette`] of an image.
///
/// Set the options, then call [`Self::extract`] on as many images as needed.
///
/// # Examples
/// ```
/// use std::num::NonZeroU32;
///
/// use auto_palette::next::{ImageRef, Palette};
///
/// // Scale images down to at most 128 × 128 pixels, faster than the default.
/// const MAX_PIXELS: NonZeroU32 = NonZeroU32::new(128 * 128).unwrap();
/// let extractor = Palette::extractor().max_pixels(MAX_PIXELS);
///
/// let pixels = [
///     255, 0, 0, 255, // Red
///     0, 0, 255, 255, // Blue
/// ];
/// let image = ImageRef::from_rgba8(&pixels, 2, 1)?;
///
/// let palette = extractor.extract(image)?;
/// assert_eq!(palette.len(), 2);
/// # Ok::<(), auto_palette::next::Error>(())
/// ```
#[derive(Debug, Clone)]
pub struct Extractor {
    /// The largest number of pixels to extract colors from. Larger images are scaled down.
    max_pixels: NonZeroU32,
    /// Scales the image down and converts its colors.
    preprocessor: Preprocessor,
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
    /// The default for `max_pixels`: 256 × 256 pixels.
    // Evaluated at compile time, so a zero fails the build instead of panicking.
    const DEFAULT_MAX_PIXELS: NonZeroU32 = NonZeroU32::new(256 * 256).unwrap();

    /// Sets the largest number of pixels to extract colors from.
    ///
    /// Larger images are scaled down to fit, keeping their aspect ratio. Fewer pixels extract
    /// faster but can miss small details. The default is 256 × 256 pixels.
    ///
    /// # Arguments
    /// * `max_pixels` - The largest number of pixels, or [`NonZeroU32::MAX`] to keep every pixel.
    ///
    /// # Returns
    /// The extractor with `max_pixels`.
    #[must_use]
    pub fn max_pixels(mut self, max_pixels: NonZeroU32) -> Self {
        self.max_pixels = max_pixels;
        self
    }

    /// Sets the algorithm that groups the pixels into segments.
    ///
    /// The default is [`Segmentation::Snic`].
    ///
    /// # Arguments
    /// * `segmentation` - The algorithm to use.
    ///
    /// # Returns
    /// The extractor with `segmentation`.
    #[must_use]
    pub fn segmentation(mut self, segmentation: Segmentation) -> Self {
        self.segmentation = segmentation.into();
        self
    }

    /// Extracts the palette of an image with the options.
    ///
    /// # Arguments
    /// * `image` - An [`ImageRef`], or an `image` crate buffer with feature `image-0_25`.
    ///
    /// # Returns
    /// The palette of `image`, empty if `image` is fully transparent.
    ///
    /// # Errors
    /// Returns an error if `image` cannot be converted into an [`ImageRef`].
    pub fn extract<'a, I>(&self, image: I) -> Result<Palette, Error>
    where
        I: TryInto<ImageRef<'a>>,
        Error: From<I::Error>,
    {
        let image = image.try_into()?;
        let scaling = Scaling::fit(image.size(), self.max_pixels);
        let image = self.preprocessor.preprocess(&image, scaling);
        let swatches = self.extract_swatches(&image, scaling);
        Ok(Palette::new(swatches))
    }

    /// Extracts the prominent colors of a prepared image.
    ///
    /// # Arguments
    /// * `image` - The prepared image.
    /// * `scaling` - How the original image was scaled down into `image`.
    ///
    /// # Returns
    /// The swatches of `image` in a fixed order, with the ratios adding up to 1.0, or none if
    /// `image` is fully transparent.
    fn extract_swatches(
        &self,
        image: &ImageBuf<AlphaColor<Color>>,
        scaling: Scaling,
    ) -> Vec<Swatch> {
        if image.pixels().iter().all(AlphaColor::is_transparent) {
            return Vec::new();
        }

        let labels = self.segmentation.label(image);
        let segments = summarize_segments(image, scaling, &labels, self.estimation);
        let scores = self.saliency.score(&segments);
        let groups = self.grouping.group(&segments, &scores);
        let positions = self.placement.place(image, scaling, &labels, &groups);
        let total_weight: f64 = groups.iter().map(|group| group.weight).sum();
        groups
            .iter()
            .zip(positions)
            .map(|(group, position)| Swatch {
                color: group.color,
                position,
                ratio: group.weight / total_weight,
                saliency: group.saliency,
            })
            .collect()
    }
}

impl Default for Extractor {
    fn default() -> Self {
        Self {
            max_pixels: Self::DEFAULT_MAX_PIXELS,
            preprocessor: Preprocessor::default(),
            segmentation: SegmentationAlgorithm::default(),
            estimation: Estimation::default(),
            saliency: Saliency::default(),
            grouping: Grouping::default(),
            placement: Placement::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;
    use crate::next::{
        image::{Position, Size},
        testing::{
            color::{BLACK, WHITE},
            extraction::image,
        },
    };

    /// A red pixel beside a blue one.
    const RED_AND_BLUE: [u8; 8] = [255, 0, 0, 255, 0, 0, 255, 255];

    /// Extracts the prominent colors of an image that was not scaled down.
    ///
    /// # Arguments
    /// * `image` - The image, the same size as the original.
    ///
    /// # Returns
    /// The swatches of `image`.
    fn extract_unscaled(image: &ImageBuf<AlphaColor<Color>>) -> Vec<Swatch> {
        let scaling = Scaling::new(image.size(), image.size());
        Extractor::default().extract_swatches(image, scaling)
    }

    #[test]
    fn test_extract_scales_down_to_max_pixels() {
        // Arrange
        // One pixel left, so red and blue are averaged into one color.
        let image = ImageRef::from_rgba8(&RED_AND_BLUE, 2, 1).unwrap();
        let extractor = Extractor::default().max_pixels(NonZeroU32::MIN);

        // Act
        let actual = extractor.extract(image).unwrap();

        // Assert
        assert_eq!(actual.len(), 1);
    }

    #[test]
    fn test_extract_keeps_small_image_by_default() {
        // Arrange
        let image = ImageRef::from_rgba8(&RED_AND_BLUE, 2, 1).unwrap();

        // Act
        let actual = Extractor::default().extract(image).unwrap();

        // Assert
        assert_eq!(actual.len(), 2);
    }

    #[rstest]
    #[case::dbscan(Segmentation::Dbscan, 1)]
    #[case::kmeans(Segmentation::KMeans, 2)]
    #[case::slic(Segmentation::Slic, 1)]
    #[case::snic(Segmentation::Snic, 1)]
    #[case::wu(Segmentation::Wu, 2)]
    fn test_extract_with_segmentation(#[case] segmentation: Segmentation, #[case] expected: usize) {
        // Arrange
        // A red pixel in a white 64x64 image, which only k-means and Wu keep apart from the white.
        let mut pixels = [255; 64 * 64 * 4];
        pixels[1..3].fill(0);
        let image = ImageRef::from_rgba8(&pixels, 64, 64).unwrap();
        let extractor = Extractor::default().segmentation(segmentation);

        // Act
        let actual = extractor.extract(image).unwrap();

        // Assert
        assert_eq!(actual.len(), expected);
    }

    #[test]
    fn test_extract_with_wu_keeps_small_area_of_similar_color() {
        // Arrange
        // A green pixel in a row of a slightly darker green.
        let mut pixels = [96, 216, 42, 255].repeat(65);
        pixels[..4].copy_from_slice(&[96, 228, 12, 255]);
        let image = ImageRef::from_rgba8(&pixels, 65, 1).unwrap();
        let extractor = Extractor::default().segmentation(Segmentation::Wu);

        // Act
        let actual = extractor.extract(image).unwrap();

        // Assert
        assert_eq!(actual.len(), 2);
    }

    #[test]
    fn test_extractor_is_send_sync() {
        // Assert
        // Users can share the extractor across threads.
        fn assert_bounds<T: Send + Sync>() {}
        assert_bounds::<Extractor>();
    }

    #[test]
    fn test_extract_swatches_single_pixel() {
        // Arrange
        let image = image(&[[Some(BLACK)]]);

        // Act
        let actual = extract_unscaled(&image);

        // Assert
        assert_eq!(actual.len(), 1);
    }

    #[test]
    fn test_extract_swatches_of_two_colors() {
        // Arrange
        let image = image(&[[Some(BLACK), Some(WHITE)]]);

        // Act
        let actual = extract_unscaled(&image);

        // Assert
        assert_eq!(actual.len(), 2);
    }

    #[test]
    fn test_extract_swatches_shares_ratio_by_weight() {
        // Arrange
        let image = image(&[[Some(BLACK), Some(WHITE), Some(WHITE), Some(WHITE)]]);

        // Act
        let actual = extract_unscaled(&image);

        // Assert
        let ratios: Vec<f64> = actual.iter().map(Swatch::ratio).collect();
        assert_eq!(ratios, [0.25, 0.75]);
    }

    #[test]
    fn test_extract_swatches_maps_position_to_original() {
        // Arrange
        // 3x1 into 2x1 puts the original pixel 2 in the second pixel.
        let image = image(&[[Some(BLACK), Some(WHITE)]]);
        let scaling = Scaling::new(Size::new(3, 1), image.size());

        // Act
        let actual = Extractor::default().extract_swatches(&image, scaling);

        // Assert
        assert_eq!(actual[1].position(), Position::new(2, 0));
    }

    #[test]
    fn test_extract_swatches_ignores_transparent_pixels() {
        // Arrange
        let image = image(&[[Some(BLACK), None]]);

        // Act
        let actual = extract_unscaled(&image);

        // Assert
        assert_eq!(actual.len(), 1);
    }

    #[test]
    fn test_extract_swatches_transparent_image() {
        // Arrange
        let image = image(&[[None, None]]);

        // Act
        let actual = extract_unscaled(&image);

        // Assert
        assert!(actual.is_empty());
    }

    #[test]
    fn test_extract_swatches_empty() {
        // Arrange
        let image = ImageBuf::new(Size::new(0, 0), Vec::new());

        // Act
        let actual = extract_unscaled(&image);

        // Assert
        assert!(actual.is_empty());
    }
}
