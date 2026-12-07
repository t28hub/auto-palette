mod builder;
mod objective;
mod query;
mod search;
mod selection;
mod swatch;

use std::borrow::Cow;

use self::selection::Selection;
pub use self::{builder::PaletteBuilder, query::SwatchQuery, swatch::Swatch};
use crate::next::{Error, ImageRef, candidate::Candidate};

/// The colors of an image, each with where it is and how much of the image it covers.
///
/// Extracting the colors is slow, but finding swatches among them is quick.
///
/// # Examples
/// ```
/// use auto_palette::next::{ImageRef, Palette};
///
/// // A red pixel beside a blue one.
/// let pixels = [255, 0, 0, 255, 0, 0, 255, 255];
/// let image = ImageRef::from_rgba8(&pixels, 2, 1)?;
///
/// let palette = Palette::extract(image)?;
/// let swatches = palette.select_swatches(6);
/// assert_eq!(swatches.len(), 2);
/// assert_eq!(swatches[0].color().to_hex_string(), "#ff0000");
/// # Ok::<(), auto_palette::next::Error>(())
/// ```
#[derive(Debug, Clone)]
pub struct Palette {
    /// The swatches, the largest ratio first, with the ratios adding up to 1.0.
    swatches: Vec<Swatch>,
    /// How much each swatch stands out, from 0.0 to 1.0, in the same order.
    saliencies: Vec<f64>,
}

impl Palette {
    /// Extracts the colors of an image with the default options.
    ///
    /// The same as `Palette::builder().extract(image)`.
    ///
    /// # Arguments
    /// * `image` - An [`ImageRef`], or an `image` crate buffer with feature `image-0_25`.
    ///
    /// # Returns
    /// The palette of `image`, empty if `image` has no opaque pixels.
    ///
    /// # Errors
    /// Returns an error if `image` cannot be converted into an [`ImageRef`].
    pub fn extract<'a, I>(image: I) -> Result<Self, Error>
    where
        I: TryInto<ImageRef<'a>>,
        Error: From<I::Error>,
    {
        Self::builder().extract(image)
    }

    /// Creates a builder to extract colors with options other than the defaults.
    ///
    /// # Returns
    /// A builder with the default options.
    #[must_use]
    pub fn builder() -> PaletteBuilder {
        PaletteBuilder::default()
    }

    /// Creates a palette of the colors extracted from an image.
    ///
    /// # Arguments
    /// * `candidates` - The candidates of the image.
    ///
    /// # Returns
    /// The palette with one swatch for each candidate, the largest ratio first and in the order of
    /// `candidates` on a tie.
    pub(crate) fn of_candidates(mut candidates: Vec<Candidate>) -> Self {
        candidates.sort_by(|first, second| second.weight().total_cmp(&first.weight()));
        let total: f64 = candidates.iter().map(|candidate| candidate.weight()).sum();
        let (swatches, saliencies) = candidates
            .iter()
            .map(|candidate| {
                let ratio = candidate.weight() / total;
                let swatch = Swatch::new(candidate.color(), candidate.position(), ratio);
                (swatch, candidate.saliency())
            })
            .unzip();
        Self {
            swatches,
            saliencies,
        }
    }

    /// Returns the number of colors of the image.
    ///
    /// # Returns
    /// The number of swatches.
    #[inline]
    #[must_use]
    pub fn len(&self) -> usize {
        self.swatches.len()
    }

    /// Checks whether the image has no colors.
    ///
    /// # Returns
    /// `true` if there are no swatches, as for an image without opaque pixels.
    #[inline]
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.swatches.is_empty()
    }

    /// Returns all the colors of the image.
    ///
    /// # Returns
    /// The swatches, the largest ratio first.
    #[inline]
    #[must_use]
    pub fn swatches(&self) -> &[Swatch] {
        &self.swatches
    }

    /// Selects the swatches that best stand for the image.
    ///
    /// Picks colors among [`Self::swatches`] that cover the parts of the image that stand out and
    /// differ from each other. Each picked color also stands for the colors nearest to it that were
    /// not picked, so the ratios add up to 1.0.
    ///
    /// With conditions in a [`SwatchQuery`], picks only among the colors that meet them, and the
    /// ratios are shares of the part of the image with those colors.
    ///
    /// # Arguments
    /// * `query` - The largest number of swatches, none for 0, or a [`SwatchQuery`].
    ///
    /// # Returns
    /// The swatches, the largest ratio first, fewer than the count if fewer colors matter enough,
    /// and none if no color meets the conditions.
    #[must_use]
    pub fn select_swatches(&self, query: impl Into<SwatchQuery>) -> Vec<Swatch> {
        let query = query.into();
        let palette = self.filter(&query);
        Selection::default().select(&palette, query.count())
    }

    /// Filters the colors that meet the conditions of a query.
    ///
    /// # Arguments
    /// * `query` - The query of the colors.
    ///
    /// # Returns
    /// The palette of the matching colors, with their ratios scaled to add up to 1.0, or `self` if
    /// every color matches.
    fn filter(&self, query: &SwatchQuery) -> Cow<'_, Self> {
        let matching: Vec<usize> = (0..self.len())
            .filter(|&index| query.matches(self.swatches[index].color()))
            .collect();
        // Keep the ratios as they are, without the rounding of scaling them by 1.0.
        if matching.len() == self.len() {
            return Cow::Borrowed(self);
        }

        let total: f64 = matching
            .iter()
            .map(|&index| self.swatches[index].ratio())
            .sum();
        let mut swatches = Vec::with_capacity(matching.len());
        let mut saliencies = Vec::with_capacity(matching.len());
        for index in matching {
            let swatch = self.swatches[index];
            let ratio = swatch.ratio() / total;
            swatches.push(Swatch::new(swatch.color(), swatch.position(), ratio));
            saliencies.push(self.saliencies[index]);
        }
        Cow::Owned(Self {
            swatches,
            saliencies,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        assert_approx_eq,
        next::color::{Color, Oklab},
    };

    /// Creates candidates of black that cover 2 pixels and white that covers 6.
    fn black_and_white() -> Vec<Candidate> {
        let white = Color::from_oklab(Oklab::new(1.0, 0.0, 0.0));
        vec![
            Candidate::new(Color::BLACK, (0, 0), 2.0, 0.5),
            Candidate::new(white, (1, 0), 6.0, 0.5),
        ]
    }

    #[test]
    fn test_extract_accepts_image_inputs() {
        // Assert: these compile.
        let _ = Palette::extract::<ImageRef<'_>>;
        #[cfg(feature = "image-0_25")]
        {
            let _ = Palette::extract::<&image::RgbaImage>;
            let _ = Palette::extract::<&image::DynamicImage>;
        }
    }

    #[cfg(feature = "image-0_25")]
    #[test]
    fn test_extract_unsupported_pixel_format() {
        // Arrange
        let image = image::DynamicImage::new_luma16(1, 1);

        // Act
        let actual = Palette::extract(&image);

        // Assert
        assert_eq!(
            actual.unwrap_err().kind(),
            crate::next::ErrorKind::UnsupportedPixelFormat
        );
    }

    #[test]
    fn test_of_candidates_orders_by_ratio() {
        // Arrange
        let candidates = black_and_white();

        // Act
        let actual = Palette::of_candidates(candidates);

        // Assert
        let ratios: Vec<f64> = actual.swatches().iter().map(Swatch::ratio).collect();
        assert_eq!(ratios, [0.75, 0.25]);
    }

    #[test]
    fn test_of_candidates_keeps_position() {
        // Arrange
        let candidates = vec![Candidate::new(Color::BLACK, (3, 4), 1.0, 0.5)];

        // Act
        let actual = Palette::of_candidates(candidates);

        // Assert
        assert_eq!(actual.swatches()[0].position(), (3, 4));
    }

    #[test]
    fn test_len() {
        // Arrange
        let palette = Palette::of_candidates(black_and_white());

        // Act
        let actual = palette.len();

        // Assert
        assert_eq!(actual, 2);
    }

    #[test]
    fn test_is_empty() {
        // Arrange
        let palette = Palette::of_candidates(Vec::new());

        // Act
        let actual = palette.is_empty();

        // Assert
        assert!(actual);
    }

    #[test]
    fn test_select_swatches_takes_count() {
        // Arrange
        let palette = Palette::of_candidates(black_and_white());

        // Act
        let actual = palette.select_swatches(1);

        // Assert
        assert_eq!(actual.len(), 1);
    }

    #[test]
    fn test_select_swatches_keeps_matching_colors() {
        // Arrange
        let palette = Palette::of_candidates(black_and_white());
        let query = SwatchQuery::new(6).lightness(0.5..);

        // Act
        let actual = palette.select_swatches(query);

        // Assert
        let colors: Vec<String> = actual
            .iter()
            .map(|swatch| swatch.color().to_hex_string())
            .collect();
        assert_eq!(colors, ["#ffffff"]);
    }

    #[test]
    fn test_select_swatches_scales_matching_ratios() {
        // Arrange
        let gray = Color::from_oklab(Oklab::new(0.5, 0.0, 0.0));
        let mut candidates = black_and_white();
        candidates.push(Candidate::new(gray, (2, 0), 2.0, 0.5));
        let palette = Palette::of_candidates(candidates);
        let query = SwatchQuery::new(6).lightness(0.4..);

        // Act
        let actual = palette.select_swatches(query);

        // Assert
        assert_eq!(actual.len(), 2);
        assert_approx_eq!(actual[0].ratio(), 0.75);
        assert_approx_eq!(actual[1].ratio(), 0.25);
    }

    #[test]
    fn test_select_swatches_without_matching_colors() {
        // Arrange
        let palette = Palette::of_candidates(black_and_white());
        let query = SwatchQuery::new(6).chroma(0.1..);

        // Act
        let actual = palette.select_swatches(query);

        // Assert
        assert_eq!(actual.len(), 0);
    }

    #[test]
    fn test_palette_is_send_sync() {
        // Assert: users can share the palette across threads.
        fn assert_bounds<T: Send + Sync>() {}
        assert_bounds::<Palette>();
    }
}
