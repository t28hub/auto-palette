use std::num::NonZeroU32;

use super::Palette;
use crate::next::{Error, ImageRef, extraction::Extractor};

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
/// // A red pixel beside a blue one.
/// let pixels = [255, 0, 0, 255, 0, 0, 255, 255];
/// let image = ImageRef::from_rgba8(&pixels, 2, 1)?;
///
/// let palette = builder.extract(image)?;
/// assert_eq!(palette.len(), 2);
/// # Ok::<(), auto_palette::next::Error>(())
/// ```
#[derive(Debug, Clone, Default)]
pub struct PaletteBuilder {
    /// Extracts the colors with the options.
    extractor: Extractor,
}

impl PaletteBuilder {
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
        self.extractor = self.extractor.max_pixels(max_pixels);
        self
    }

    /// Extracts the colors of an image with the options.
    ///
    /// # Arguments
    /// * `image` - An [`ImageRef`], or an `image` crate buffer with feature `image-0_25`.
    ///
    /// # Returns
    /// The palette of `image`, empty if `image` has no opaque pixels.
    ///
    /// # Errors
    /// Returns an error if `image` cannot be converted into an [`ImageRef`].
    pub fn extract<'a, I>(&self, image: I) -> Result<Palette, Error>
    where
        I: TryInto<ImageRef<'a>>,
        Error: From<I::Error>,
    {
        let image = image.try_into()?;
        let candidates = self.extractor.extract(&image);
        Ok(Palette::of_candidates(candidates))
    }
}

#[cfg(test)]
mod tests {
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

    #[test]
    fn test_builder_is_send_sync() {
        // Assert: users can share the options across threads.
        fn assert_bounds<T: Send + Sync>() {}
        assert_bounds::<PaletteBuilder>();
    }
}
