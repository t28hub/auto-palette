use crate::next::{
    Error,
    ImageRef,
    builder::PaletteBuilder,
    extraction::ExtractedColor,
    query::SwatchQuery,
    selection::{SelectionProblem, Strategy},
    swatch::{ScoredSwatch, Swatch},
};

/// The colors of an image, each with where it is and how much of the image it covers.
///
/// Extracting the colors is slow, but finding swatches among them is quick.
///
/// # Examples
/// ```
/// use auto_palette::next::{ImageRef, Palette};
///
/// let pixels = [
///     255, 0, 0, 255, // Red
///     0, 0, 255, 255, // Blue
/// ];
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
    /// The palette of `image`, empty if `image` is fully transparent.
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
    /// * `colors` - The colors extracted from the image.
    ///
    /// # Returns
    /// The palette of `colors`, the largest ratio first and in the given order on a tie.
    pub(crate) fn of_colors(mut colors: Vec<ExtractedColor>) -> Self {
        colors.sort_by(|first, second| second.weight().total_cmp(&first.weight()));
        let total: f64 = colors.iter().map(|color| color.weight()).sum();
        let (swatches, saliencies) = colors
            .iter()
            .map(|extracted| {
                let ratio = extracted.weight() / total;
                let swatch = Swatch::new(extracted.color(), extracted.position(), ratio);
                (swatch, extracted.saliency())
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
    /// `true` if there are no swatches, as for a fully transparent image.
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
    /// not picked, and its ratio includes theirs, so the ratios add up to 1.0.
    ///
    /// With a condition in a [`SwatchQuery`], picks only among the colors that meet it, leaning
    /// toward those that meet it better. The ratios are still shares of the whole image, so they add
    /// up to the share of the colors that meet the condition, which can be less than 1.0.
    ///
    /// An [`Effort`](crate::next::Effort) in the query trades how good the swatches are for speed.
    ///
    /// # Arguments
    /// * `query` - The largest number of swatches, none for 0, or a [`SwatchQuery`].
    ///
    /// # Returns
    /// The swatches, the largest ratio first, fewer than the count if fewer colors matter enough,
    /// and none if no color meets the condition.
    #[must_use]
    pub fn select_swatches(&self, query: impl Into<SwatchQuery>) -> Vec<Swatch> {
        let query = query.into();
        if query.count() == 0 {
            return Vec::new();
        }

        let mut scored_swatches = Vec::with_capacity(self.len());
        for (&swatch, &saliency) in self.swatches.iter().zip(&self.saliencies) {
            let Some(degree) = query.measure(swatch.color()) else {
                continue;
            };
            scored_swatches.push(ScoredSwatch {
                swatch,
                saliency,
                degree,
            });
        }

        let problem = SelectionProblem::of_swatches(&scored_swatches, query.count());
        Strategy::from(query.selection_effort()).apply(&problem)
    }
}

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;

    use super::*;
    use crate::next::{
        color::{Color, LinearRgb, Rgb},
        image::Position,
        mood::Mood,
        testing::color::{BLACK, WHITE},
    };

    /// Creates a color from its sRGB values.
    fn rgb(r: u8, g: u8, b: u8) -> Color {
        Color::from_linear_rgb(LinearRgb::from(Rgb::new(r, g, b)))
    }

    /// Creates black that covers 2 pixels and white that covers 6.
    fn black_and_white() -> Vec<ExtractedColor> {
        vec![
            ExtractedColor::new(BLACK, Position::new(0, 0), 2.0, 0.5),
            ExtractedColor::new(WHITE, Position::new(1, 0), 6.0, 0.5),
        ]
    }

    /// Creates white that covers 6 pixels, red that covers 3, and blue that covers 1.
    fn white_red_and_blue() -> Vec<ExtractedColor> {
        vec![
            ExtractedColor::new(WHITE, Position::new(0, 0), 6.0, 0.5),
            ExtractedColor::new(rgb(255, 0, 0), Position::new(1, 0), 3.0, 0.5),
            ExtractedColor::new(rgb(0, 0, 255), Position::new(2, 0), 1.0, 0.5),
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
    fn test_of_colors_orders_by_ratio() {
        // Arrange
        let colors = black_and_white();

        // Act
        let actual = Palette::of_colors(colors);

        // Assert
        let ratios: Vec<f64> = actual.swatches().iter().map(Swatch::ratio).collect();
        assert_eq!(ratios, [0.75, 0.25]);
    }

    #[test]
    fn test_of_colors_keeps_position() {
        // Arrange
        let colors = vec![ExtractedColor::new(BLACK, Position::new(3, 4), 1.0, 0.5)];

        // Act
        let actual = Palette::of_colors(colors);

        // Assert
        assert_eq!(actual.swatches()[0].position(), Position::new(3, 4));
    }

    #[test]
    fn test_len() {
        // Arrange
        let palette = Palette::of_colors(black_and_white());

        // Act
        let actual = palette.len();

        // Assert
        assert_eq!(actual, 2);
    }

    #[test]
    fn test_is_empty() {
        // Arrange
        let palette = Palette::of_colors(Vec::new());

        // Act
        let actual = palette.is_empty();

        // Assert
        assert!(actual);
    }

    #[test]
    fn test_select_swatches_takes_count() {
        // Arrange
        let palette = Palette::of_colors(black_and_white());

        // Act
        let actual = palette.select_swatches(1);

        // Assert
        assert_eq!(actual.len(), 1);
    }

    #[test]
    fn test_select_swatches_zero_count() {
        // Arrange
        let palette = Palette::of_colors(black_and_white());

        // Act
        let actual = palette.select_swatches(0);

        // Assert
        assert_eq!(actual.len(), 0);
    }

    #[test]
    fn test_select_swatches_keeps_matching_colors() {
        // Arrange
        let palette = Palette::of_colors(black_and_white());
        let query = SwatchQuery::new(6).mood(Mood::value(0.5..));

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
    fn test_select_swatches_keeps_ratios_of_matching_colors() {
        // Arrange
        let palette = Palette::of_colors(white_red_and_blue());
        let query = SwatchQuery::new(6).mood(Mood::VIVID);

        // Act
        let actual = palette.select_swatches(query);

        // Assert
        assert_eq!(actual.len(), 2);
        assert_abs_diff_eq!(actual[0].ratio(), 0.3, epsilon = 1e-6);
        assert_abs_diff_eq!(actual[1].ratio(), 0.1, epsilon = 1e-6);
    }

    #[test]
    fn test_select_swatches_adds_ratios_of_unpicked_matching_colors() {
        // Arrange
        let palette = Palette::of_colors(white_red_and_blue());
        let query = SwatchQuery::new(1).mood(Mood::VIVID);

        // Act
        let actual = palette.select_swatches(query);

        // Assert
        // The red also stands for the blue, but not for the white.
        assert_eq!(actual.len(), 1);
        assert_abs_diff_eq!(actual[0].ratio(), 0.4, epsilon = 1e-6);
    }

    #[test]
    fn test_select_swatches_without_matching_colors() {
        // Arrange
        let palette = Palette::of_colors(black_and_white());
        let query = SwatchQuery::new(6).mood(Mood::saturation(0.1..));

        // Act
        let actual = palette.select_swatches(query);

        // Assert
        assert_eq!(actual.len(), 0);
    }

    #[test]
    fn test_select_swatches_prefers_color_meeting_mood_better() {
        // Arrange
        // The dark red comes first, so a tie would pick it.
        let colors = vec![
            ExtractedColor::new(rgb(160, 0, 0), Position::new(0, 0), 1.0, 0.5),
            ExtractedColor::new(rgb(255, 0, 0), Position::new(1, 0), 1.0, 0.5),
        ];
        let palette = Palette::of_colors(colors);
        let query = SwatchQuery::new(1).mood(Mood::VIVID);

        // Act
        let actual = palette.select_swatches(query);

        // Assert
        let colors: Vec<String> = actual
            .iter()
            .map(|swatch| swatch.color().to_hex_string())
            .collect();
        assert_eq!(colors, ["#ff0000"]);
    }

    #[test]
    fn test_select_swatches_keeps_distinct_hue_meeting_mood() {
        // Arrange
        // Two similar pinks, and a lavender that covers a quarter but meets the mood less.
        let colors = vec![
            ExtractedColor::new(rgb(255, 194, 194), Position::new(0, 0), 18.0, 0.5),
            ExtractedColor::new(rgb(255, 210, 210), Position::new(1, 0), 18.0, 0.5),
            ExtractedColor::new(rgb(230, 230, 255), Position::new(2, 0), 12.0, 0.5),
        ];
        let palette = Palette::of_colors(colors);
        let query = SwatchQuery::new(2).mood(Mood::PASTEL);

        // Act
        let actual = palette.select_swatches(query);

        // Assert
        let colors: Vec<String> = actual
            .iter()
            .map(|swatch| swatch.color().to_hex_string())
            .collect();
        assert_eq!(colors, ["#ffc2c2", "#e6e6ff"]);
    }

    #[test]
    fn test_palette_is_send_sync() {
        // Assert: users can share the palette across threads.
        fn assert_bounds<T: Send + Sync>() {}
        assert_bounds::<Palette>();
    }
}
