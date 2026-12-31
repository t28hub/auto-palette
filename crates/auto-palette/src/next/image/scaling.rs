use std::{num::NonZeroU32, ops::Range};

use super::{Position, Size};

/// How an image is scaled down, as the cell of original pixels that each scaled pixel stands for.
///
/// The cells split each side into runs of whole pixels, so every original pixel falls in exactly
/// one cell. Scaling the pixels, weighing them, and placing them back in the original image all
/// follow the same cells.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Scaling {
    /// The size of the original image.
    original: Size,
    /// The size of the scaled image, at most `original` along each side.
    scaled: Size,
}

impl Scaling {
    /// Creates a scaling between two sizes.
    ///
    /// # Arguments
    /// * `original` - The size of the original image.
    /// * `scaled` - The size of the scaled image, at most `original` along each side.
    ///
    /// # Returns
    /// The scaling from `original` to `scaled`.
    #[inline]
    pub(crate) const fn new(original: Size, scaled: Size) -> Self {
        Self { original, scaled }
    }

    /// Scales an image down to fit in a number of pixels, keeping its aspect ratio.
    ///
    /// # Arguments
    /// * `original` - The size of the original image.
    /// * `max_pixels` - The largest number of scaled pixels.
    ///
    /// # Returns
    /// The scaling of `original`, the same size if it already fits.
    pub(crate) fn fit(original: Size, max_pixels: NonZeroU32) -> Self {
        let scaled = original.fit(max_pixels);
        Self::new(original, scaled)
    }

    /// Returns the size of the original image.
    ///
    /// # Returns
    /// The size of the image that is scaled down.
    #[inline]
    pub(crate) const fn original_size(self) -> Size {
        self.original
    }

    /// Returns the size of the scaled image.
    ///
    /// # Returns
    /// The size, at most the original size along each side.
    #[inline]
    pub(crate) const fn scaled_size(self) -> Size {
        self.scaled
    }

    /// Computes the original columns in the cell of a scaled column.
    ///
    /// # Arguments
    /// * `x` - The column in the scaled image.
    ///
    /// # Returns
    /// The original columns, at least one.
    pub(crate) fn columns_of(self, x: u32) -> Range<u32> {
        cell(x, self.scaled.width, self.original.width)
    }

    /// Computes the original rows in the cell of a scaled row.
    ///
    /// # Arguments
    /// * `y` - The row in the scaled image.
    ///
    /// # Returns
    /// The original rows, at least one.
    pub(crate) fn rows_of(self, y: u32) -> Range<u32> {
        cell(y, self.scaled.height, self.original.height)
    }

    /// Counts the original pixels that one scaled pixel stands for.
    ///
    /// # Arguments
    /// * `position` - The pixel in the scaled image.
    ///
    /// # Returns
    /// The number of original pixels in the cell, at least one.
    pub(crate) fn pixel_count_of(self, position: Position) -> u64 {
        let columns = self.columns_of(position.x);
        let rows = self.rows_of(position.y);
        columns.len() as u64 * rows.len() as u64
    }

    /// Computes the original pixel at the center of the cell of one scaled pixel.
    ///
    /// # Arguments
    /// * `position` - The pixel in the scaled image.
    ///
    /// # Returns
    /// The pixel in the original image.
    pub(crate) fn center_of(self, position: Position) -> Position {
        let x = middle(self.columns_of(position.x));
        let y = middle(self.rows_of(position.y));
        Position::new(x, y)
    }
}

/// Computes the cell of one scaled index along one side.
///
/// # Arguments
/// * `index` - The scaled index.
/// * `scaled` - The number of scaled pixels along the side, at least one.
/// * `original` - The number of original pixels along the same side, at least `scaled`.
///
/// # Returns
/// The original indices of the cell, at least one.
fn cell(index: u32, scaled: u32, original: u32) -> Range<u32> {
    cell_start(index, scaled, original)..cell_start(index + 1, scaled, original)
}

/// Computes the first original index of the cell of one scaled index along one side.
///
/// # Arguments
/// * `index` - The scaled index, up to `scaled` for the end of the side.
/// * `scaled` - The number of scaled pixels along the side, at least one.
/// * `original` - The number of original pixels along the same side, at least `scaled`.
///
/// # Returns
/// The first original index at or after `index * original / scaled`.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the start of a cell is at most `original`"
)]
fn cell_start(index: u32, scaled: u32, original: u32) -> u32 {
    // In units of `1 / scaled` original pixels, to stay in integers.
    let start = u64::from(index) * u64::from(original);
    start.div_ceil(u64::from(scaled)) as u32
}

/// Computes the middle index of a cell along one side.
///
/// # Arguments
/// * `cell` - The original indices of the cell, at least one.
///
/// # Returns
/// The middle index, the later one of an even number.
fn middle(cell: Range<u32>) -> u32 {
    cell.start + (cell.end - cell.start) / 2
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use rstest::rstest;

    use super::*;

    #[test]
    fn test_fit() {
        // Act
        let actual = Scaling::fit(Size::new(60, 40), NonZeroU32::new(8).unwrap());

        // Assert
        assert_eq!(actual.scaled_size(), Size::new(3, 2));
    }

    #[test]
    fn test_original_size() {
        // Arrange
        let scaling = Scaling::new(Size::new(4, 2), Size::new(2, 1));

        // Act
        let actual = scaling.original_size();

        // Assert
        assert_eq!(actual, Size::new(4, 2));
    }

    #[test]
    fn test_scaled_size() {
        // Arrange
        let scaling = Scaling::new(Size::new(4, 2), Size::new(2, 1));

        // Act
        let actual = scaling.scaled_size();

        // Assert
        assert_eq!(actual, Size::new(2, 1));
    }

    #[test]
    fn test_columns_of() {
        // Arrange: 5 into 2 puts the original columns 3 and 4 in the scaled column 1.
        let scaling = Scaling::new(Size::new(5, 1), Size::new(2, 1));

        // Act
        let actual = scaling.columns_of(1);

        // Assert
        assert_eq!(actual, 3..5);
    }

    #[test]
    fn test_rows_of() {
        // Arrange: 5 into 2 puts the original rows 0 to 2 in the scaled row 0.
        let scaling = Scaling::new(Size::new(1, 5), Size::new(1, 2));

        // Act
        let actual = scaling.rows_of(0);

        // Assert
        assert_eq!(actual, 0..3);
    }

    proptest! {
        #[test]
        fn test_fit_keeps_scaled_size_in_limits(
            width in 1..=1024u32,
            height in 1..=1024u32,
            max_pixels in 1..=1024u32,
        ) {
            // Arrange
            let original = Size::new(width, height);
            let max_pixels = NonZeroU32::new(max_pixels).unwrap();

            // Act
            let actual = Scaling::fit(original, max_pixels);

            // Assert
            let scaled = actual.scaled_size();
            prop_assert!((1..=width).contains(&scaled.width));
            prop_assert!((1..=height).contains(&scaled.height));
            prop_assert!(scaled.pixel_count() <= max_pixels.get() as usize);
        }

        #[test]
        fn test_fit_covers_every_original_pixel_once(
            width in 1..=1024u32,
            height in 1..=1024u32,
            max_pixels in 1..=1024u32,
        ) {
            // Arrange
            let original = Size::new(width, height);
            let max_pixels = NonZeroU32::new(max_pixels).unwrap();

            // Act
            let actual = Scaling::fit(original, max_pixels);

            // Assert
            let scaled = actual.scaled_size();
            let columns: Vec<u32> = (0..scaled.width).flat_map(|x| actual.columns_of(x)).collect();
            let rows: Vec<u32> = (0..scaled.height).flat_map(|y| actual.rows_of(y)).collect();
            prop_assert_eq!(columns, (0..width).collect::<Vec<u32>>());
            prop_assert_eq!(rows, (0..height).collect::<Vec<u32>>());
        }
    }

    #[rstest]
    #[case::same_size(Size::new(2, 2), Position::new(1, 1), 1)]
    #[case::two_columns(Size::new(3, 2), Position::new(0, 0), 2)]
    #[case::one_column(Size::new(3, 2), Position::new(1, 0), 1)]
    #[case::two_columns_and_rows(Size::new(3, 3), Position::new(0, 0), 4)]
    fn test_pixel_count_of(
        #[case] original: Size,
        #[case] position: Position,
        #[case] expected: u64,
    ) {
        // Arrange: 2x2 scaled pixels.
        let scaling = Scaling::new(original, Size::new(2, 2));

        // Act
        let actual = scaling.pixel_count_of(position);

        // Assert
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_center_of() {
        // Arrange: the scaled pixel (1, 0) covers the original columns 2..4 and rows 0..2.
        let scaling = Scaling::new(Size::new(4, 4), Size::new(2, 2));

        // Act
        let actual = scaling.center_of(Position::new(1, 0));

        // Assert
        assert_eq!(actual, Position::new(3, 1));
    }

    #[rstest]
    #[case::same_size(1, 4, 4, 1..2)]
    #[case::four_into_two(1, 2, 4, 2..4)]
    #[case::five_into_two_first(0, 2, 5, 0..3)]
    #[case::five_into_two_second(1, 2, 5, 3..5)]
    #[case::one_more_original(1, 256, 257, 2..3)]
    fn test_cell(
        #[case] index: u32,
        #[case] scaled: u32,
        #[case] original: u32,
        #[case] expected: Range<u32>,
    ) {
        // Act
        let actual = cell(index, scaled, original);

        // Assert
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_cell_covers_every_original_once() {
        // Act
        let actual: Vec<u32> = (0..3).flat_map(|index| cell(index, 3, 7)).collect();

        // Assert
        assert_eq!(actual, (0..7).collect::<Vec<u32>>());
    }

    #[rstest]
    #[case::one(2..3, 2)]
    #[case::odd(0..3, 1)]
    #[case::even(2..4, 3)]
    fn test_middle(#[case] cell: Range<u32>, #[case] expected: u32) {
        // Act
        let actual = middle(cell);

        // Assert
        assert_eq!(actual, expected);
    }
}
