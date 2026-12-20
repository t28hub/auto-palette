use crate::next::{color::Color, mood::Mood};

/// The number of swatches to select and a condition on their colors.
///
/// A number of swatches converts into a query without a condition.
///
/// # Examples
/// ```
/// use auto_palette::next::{ImageRef, Mood, Palette, SwatchQuery};
///
/// // A red pixel beside a white one.
/// let pixels = [255, 0, 0, 255, 255, 255, 255, 255];
/// let image = ImageRef::from_rgba8(&pixels, 2, 1)?;
/// let palette = Palette::extract(image)?;
///
/// // Up to 6 vivid colors.
/// let query = SwatchQuery::new(6).mood(Mood::saturation(0.5..));
/// let swatches = palette.select_swatches(query);
/// assert_eq!(swatches.len(), 1);
/// assert_eq!(swatches[0].color().to_hex_string(), "#ff0000");
/// # Ok::<(), auto_palette::next::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct SwatchQuery {
    /// The largest number of swatches.
    count: usize,
    /// The condition on the colors, if any.
    mood: Option<Mood>,
}

impl SwatchQuery {
    /// Creates a query for swatches of any color.
    ///
    /// # Arguments
    /// * `count` - The largest number of swatches, none for 0.
    ///
    /// # Returns
    /// A query without a condition on the colors.
    #[must_use]
    pub const fn new(count: usize) -> Self {
        Self { count, mood: None }
    }

    /// Sets the condition on the colors, in place of any set before.
    ///
    /// # Arguments
    /// * `mood` - The condition, which [`Mood::and`] can make from several.
    ///
    /// # Returns
    /// The query, selecting only colors that meet `mood` to a degree of 0.5 or more.
    #[must_use]
    pub fn mood(mut self, mood: Mood) -> Self {
        self.mood = Some(mood);
        self
    }

    /// Returns the largest number of swatches.
    ///
    /// # Returns
    /// The number given to [`Self::new`].
    #[inline]
    pub(crate) const fn count(&self) -> usize {
        self.count
    }

    /// Measures how well a color meets the condition, if well enough to be selected.
    ///
    /// # Arguments
    /// * `color` - The color to measure.
    ///
    /// # Returns
    /// The degree, 1.0 without a condition, or `None` if `color` meets it to less than 0.5.
    pub(crate) fn measure(&self, color: Color) -> Option<f64> {
        /// The degree at which a color is as much inside a condition as outside it.
        const CROSSOVER: f64 = 0.5;

        let Some(mood) = &self.mood else {
            return Some(1.0);
        };
        let degree = mood.score(color);
        (degree >= CROSSOVER).then_some(degree)
    }
}

/// Same as [`SwatchQuery::new`].
impl From<usize> for SwatchQuery {
    #[inline]
    fn from(count: usize) -> Self {
        Self::new(count)
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;
    use crate::next::testing::color::{BLACK, WHITE};

    #[rstest]
    #[case::black(BLACK)]
    #[case::white(WHITE)]
    fn test_new_measures_any_color_fully(#[case] color: Color) {
        // Arrange
        let query = SwatchQuery::new(6);

        // Act
        let actual = query.measure(color);

        // Assert
        assert_eq!(actual, Some(1.0));
    }

    #[rstest]
    #[case::black(BLACK, None)]
    #[case::white(WHITE, Some(1.0))]
    fn test_mood_measures_colors_meeting_mood(#[case] color: Color, #[case] expected: Option<f64>) {
        // Arrange
        let query = SwatchQuery::new(6).mood(Mood::value(0.5..));

        // Act
        let actual = query.measure(color);

        // Assert
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_mood_replaces_earlier_mood() {
        // Arrange
        let query = SwatchQuery::new(6)
            .mood(Mood::value(..0.5))
            .mood(Mood::value(0.5..));

        // Act
        let actual = query.measure(WHITE);

        // Assert
        assert_eq!(actual, Some(1.0));
    }

    #[test]
    fn test_from_usize() {
        // Act
        let actual = SwatchQuery::from(6);

        // Assert
        assert_eq!(actual, SwatchQuery::new(6));
    }
}
