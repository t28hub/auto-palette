use std::num::NonZeroU32;

use crate::next::{
    Error,
    ImageRef,
    Segmentation,
    extraction::{Extractor, Preprocessor},
    image::Scaling,
    palette::Palette,
};

/// The options for extracting a [`Palette`].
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
/// let builder = Palette::builder().max_pixels(MAX_PIXELS);
///
/// let pixels = [
///     255, 0, 0, 255, // Red
///     0, 0, 255, 255, // Blue
/// ];
/// let image = ImageRef::from_rgba8(&pixels, 2, 1)?;
///
/// let palette = builder.extract(image)?;
/// assert_eq!(palette.len(), 2);
/// # Ok::<(), auto_palette::next::Error>(())
/// ```
#[derive(Debug, Clone)]
pub struct PaletteBuilder {
    /// The largest number of pixels to extract colors from. Larger images are scaled down.
    max_pixels: NonZeroU32,
    /// Scales the image down and converts its colors.
    preprocessor: Preprocessor,
    /// Extracts the colors of the prepared image.
    extractor: Extractor,
}

impl PaletteBuilder {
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
    /// The builder with `max_pixels`.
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
    /// The builder with `segmentation`.
    #[must_use]
    pub fn segmentation(mut self, segmentation: Segmentation) -> Self {
        self.extractor = self.extractor.with_segmentation(segmentation.into());
        self
    }

    /// Extracts the colors of an image with the options.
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
        let colors = self.extractor.extract(&image, scaling);
        Ok(Palette::of_colors(colors))
    }
}

impl Default for PaletteBuilder {
    fn default() -> Self {
        Self {
            max_pixels: Self::DEFAULT_MAX_PIXELS,
            preprocessor: Preprocessor::default(),
            extractor: Extractor::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    /// A red pixel beside a blue one.
    const RED_AND_BLUE: [u8; 8] = [255, 0, 0, 255, 0, 0, 255, 255];

    #[test]
    fn test_extract_scales_down_to_max_pixels() {
        // Arrange: one pixel left, so red and blue are averaged into one color.
        let image = ImageRef::from_rgba8(&RED_AND_BLUE, 2, 1).unwrap();
        let builder = PaletteBuilder::default().max_pixels(NonZeroU32::MIN);

        // Act
        let actual = builder.extract(image).unwrap();

        // Assert
        assert_eq!(actual.len(), 1);
    }

    #[test]
    fn test_extract_keeps_small_image_by_default() {
        // Arrange
        let image = ImageRef::from_rgba8(&RED_AND_BLUE, 2, 1).unwrap();

        // Act
        let actual = PaletteBuilder::default().extract(image).unwrap();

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
        let builder = PaletteBuilder::default().segmentation(segmentation);

        // Act
        let actual = builder.extract(image).unwrap();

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
        let builder = PaletteBuilder::default().segmentation(Segmentation::Wu);

        // Act
        let actual = builder.extract(image).unwrap();

        // Assert
        assert_eq!(actual.len(), 2);
    }

    #[test]
    fn test_builder_is_send_sync() {
        // Assert: users can share the options across threads.
        fn assert_bounds<T: Send + Sync>() {}
        assert_bounds::<PaletteBuilder>();
    }
}
