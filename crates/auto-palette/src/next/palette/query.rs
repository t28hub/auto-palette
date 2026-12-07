use std::ops::{Bound, RangeBounds};

use crate::next::color::Color;

/// The number of swatches to select and the conditions on their colors.
///
/// A number of swatches converts into a query without conditions.
///
/// # Examples
/// ```
/// use auto_palette::next::{ImageRef, Palette, SwatchQuery};
///
/// // A red pixel beside a white one.
/// let pixels = [255, 0, 0, 255, 255, 255, 255, 255];
/// let image = ImageRef::from_rgba8(&pixels, 2, 1)?;
/// let palette = Palette::extract(image)?;
///
/// // Up to 6 vivid colors.
/// let query = SwatchQuery::new(6).chroma(0.1..);
/// let swatches = palette.select_swatches(query);
/// assert_eq!(swatches.len(), 1);
/// assert_eq!(swatches[0].color().to_hex_string(), "#ff0000");
/// # Ok::<(), auto_palette::next::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SwatchQuery {
    /// The largest number of swatches.
    count: usize,
    /// The range of the OKLCh lightness of the colors.
    lightness: (Bound<f64>, Bound<f64>),
    /// The range of the OKLCh chroma of the colors.
    chroma: (Bound<f64>, Bound<f64>),
}

impl SwatchQuery {
    /// Creates a query for swatches of any color.
    ///
    /// # Arguments
    /// * `count` - The largest number of swatches, none for 0.
    ///
    /// # Returns
    /// A query without conditions on the colors.
    #[must_use]
    pub const fn new(count: usize) -> Self {
        Self {
            count,
            lightness: (Bound::Unbounded, Bound::Unbounded),
            chroma: (Bound::Unbounded, Bound::Unbounded),
        }
    }

    /// Sets the range of the lightness of the colors.
    ///
    /// # Arguments
    /// * `range` - The range of the OKLCh lightness, from 0.0 for black to 1.0 for white.
    ///
    /// # Returns
    /// The query, selecting only colors whose lightness is in `range`.
    #[must_use]
    pub fn lightness(mut self, range: impl RangeBounds<f64>) -> Self {
        self.lightness = bounds(&range);
        self
    }

    /// Sets the range of the chroma of the colors.
    ///
    /// # Arguments
    /// * `range` - The range of the OKLCh chroma, from 0.0 for a gray to about 0.32 for the most
    ///   vivid sRGB colors.
    ///
    /// # Returns
    /// The query, selecting only colors whose chroma is in `range`.
    #[must_use]
    pub fn chroma(mut self, range: impl RangeBounds<f64>) -> Self {
        self.chroma = bounds(&range);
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

    /// Checks whether a color meets the conditions of the query.
    ///
    /// # Arguments
    /// * `color` - The color to check.
    ///
    /// # Returns
    /// `true` if the lightness and the chroma of `color` are in their ranges.
    pub(crate) fn matches(&self, color: Color) -> bool {
        let oklch = color.to_oklch();
        self.lightness.contains(&oklch.l) && self.chroma.contains(&oklch.c)
    }
}

/// Same as [`SwatchQuery::new`].
impl From<usize> for SwatchQuery {
    #[inline]
    fn from(count: usize) -> Self {
        Self::new(count)
    }
}

/// Copies the bounds of a range, so the query does not depend on the type of the range.
///
/// # Arguments
/// * `range` - The range to copy.
///
/// # Returns
/// The start and end bounds of `range`.
fn bounds(range: &impl RangeBounds<f64>) -> (Bound<f64>, Bound<f64>) {
    (range.start_bound().cloned(), range.end_bound().cloned())
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;
    use crate::next::color::Oklab;

    /// Creates a gray of the lightness.
    fn gray(lightness: f64) -> Color {
        Color::from_oklab(Oklab::new(lightness, 0.0, 0.0))
    }

    /// Creates a color of the chroma, with lightness 0.5.
    fn colored(chroma: f64) -> Color {
        Color::from_oklab(Oklab::new(0.5, chroma, 0.0))
    }

    #[rstest]
    #[case::black(gray(0.0))]
    #[case::white(gray(1.0))]
    #[case::vivid(colored(0.2))]
    fn test_new_matches_any_color(#[case] color: Color) {
        // Arrange
        let query = SwatchQuery::new(6);

        // Act
        let actual = query.matches(color);

        // Assert
        assert!(actual);
    }

    #[rstest]
    #[case::below(gray(0.2), false)]
    #[case::start(gray(0.4), true)]
    #[case::inside(gray(0.5), true)]
    #[case::end(gray(0.6), false)]
    fn test_lightness_matches_colors_in_range(#[case] color: Color, #[case] expected: bool) {
        // Arrange
        let query = SwatchQuery::new(6).lightness(0.4..0.6);

        // Act
        let actual = query.matches(color);

        // Assert
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case::gray(colored(0.0), false)]
    #[case::start(colored(0.1), true)]
    #[case::vivid(colored(0.2), true)]
    fn test_chroma_matches_colors_in_range(#[case] color: Color, #[case] expected: bool) {
        // Arrange
        let query = SwatchQuery::new(6).chroma(0.1..);

        // Act
        let actual = query.matches(color);

        // Assert
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_from_usize() {
        // Act
        let actual = SwatchQuery::from(6);

        // Assert
        assert_eq!(actual, SwatchQuery::new(6));
    }
}
