use std::ops::Range;

use crate::next::image::Size;

/// The cells of original pixels that the pixels of a prepared image stand for.
#[derive(Debug, Clone, Copy)]
pub(super) struct Cells {
    /// The size of the original image.
    original: Size,
    /// The size of the prepared image, at most `original` along each side.
    prepared: Size,
}

impl Cells {
    /// Creates the cells of a prepared image.
    ///
    /// # Arguments
    /// * `original` - The size of the original image.
    /// * `prepared` - The size of the prepared image, at most `original` along each side.
    ///
    /// # Returns
    /// The cells of each pixel of the prepared image.
    #[inline]
    pub(super) const fn new(original: Size, prepared: Size) -> Self {
        Self { original, prepared }
    }

    /// Counts the original pixels that one prepared pixel stands for.
    ///
    /// # Arguments
    /// * `index` - The index of the prepared pixel, row by row.
    ///
    /// # Returns
    /// The number of original pixels in the cell, at least one.
    pub(super) fn count_pixels(self, index: usize) -> f64 {
        let (column, row) = self.locate(index);
        let columns = find_cell(column, self.prepared.width, self.original.width);
        let rows = find_cell(row, self.prepared.height, self.original.height);
        columns.len() as f64 * rows.len() as f64
    }

    /// Finds the original pixel at the center of the cell of one prepared pixel.
    ///
    /// # Arguments
    /// * `column` - The column of the prepared pixel.
    /// * `row` - The row of the prepared pixel.
    ///
    /// # Returns
    /// The column and row of the original pixel.
    pub(super) fn find_center(self, column: u32, row: u32) -> (u32, u32) {
        let x = find_center(column, self.prepared.width, self.original.width);
        let y = find_center(row, self.prepared.height, self.original.height);
        (x, y)
    }

    /// Finds the column and row of a prepared pixel.
    ///
    /// # Arguments
    /// * `index` - The index of the prepared pixel, row by row.
    ///
    /// # Returns
    /// The column and row of the pixel.
    fn locate(self, index: usize) -> (u32, u32) {
        let width = self.prepared.width as usize;
        let column = (index % width) as u32;
        let row = (index / width) as u32;
        (column, row)
    }
}

/// Finds the source pixels that fall in one scaled pixel along one side.
///
/// # Arguments
/// * `index` - The scaled index.
/// * `target` - The number of scaled pixels along the side, at least one.
/// * `source` - The number of source pixels along the same side, at least `target`.
///
/// # Returns
/// The source indices of the cell, at least one.
pub(super) fn find_cell(index: u32, target: u32, source: u32) -> Range<u32> {
    let (target, source) = (u64::from(target), u64::from(source));
    // The first source index that falls in `index` or a later scaled index.
    let find_first = |index: u64| (index * source).div_ceil(target) as u32;
    find_first(u64::from(index))..find_first(u64::from(index) + 1)
}

/// Finds the source pixel at the center of one scaled pixel along one side.
///
/// # Arguments
/// * `index` - The scaled index.
/// * `target` - The number of scaled pixels along the side, at least one.
/// * `source` - The number of source pixels along the same side, at least `target`.
///
/// # Returns
/// The middle source index of the cell, the later one of an even number.
pub(super) fn find_center(index: u32, target: u32, source: u32) -> u32 {
    let cell = find_cell(index, target, source);
    cell.start + (cell.end - cell.start) / 2
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::same_size(Size::new(2, 2), 3, 1.0)]
    #[case::two_columns(Size::new(3, 2), 0, 2.0)]
    #[case::one_column(Size::new(3, 2), 1, 1.0)]
    #[case::two_columns_and_rows(Size::new(3, 3), 0, 4.0)]
    fn test_count_pixels(#[case] original: Size, #[case] index: usize, #[case] expected: f64) {
        // Arrange: 2x2 prepared pixels.
        let cells = Cells::new(original, Size::new(2, 2));

        // Act
        let actual = cells.count_pixels(index);

        // Assert
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_cells_find_center() {
        // Arrange: the prepared pixel (1, 0) covers the original columns 2..4 and rows 0..2.
        let cells = Cells::new(Size::new(4, 4), Size::new(2, 2));

        // Act
        let actual = cells.find_center(1, 0);

        // Assert
        assert_eq!(actual, (3, 1));
    }

    #[rstest]
    #[case::same_size(1, 4, 4, 1..2)]
    #[case::four_into_two(1, 2, 4, 2..4)]
    #[case::five_into_two_first(0, 2, 5, 0..3)]
    #[case::five_into_two_second(1, 2, 5, 3..5)]
    #[case::one_more_source(1, 256, 257, 2..3)]
    fn test_find_cell(
        #[case] index: u32,
        #[case] target: u32,
        #[case] source: u32,
        #[case] expected: Range<u32>,
    ) {
        // Act
        let actual = find_cell(index, target, source);

        // Assert
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_find_cell_covers_every_source_once() {
        // Act
        let actual: Vec<u32> = (0..3).flat_map(|index| find_cell(index, 3, 7)).collect();

        // Assert
        assert_eq!(actual, (0..7).collect::<Vec<u32>>());
    }

    #[rstest]
    #[case::same_size(1, 4, 4, 1)]
    #[case::odd_cell(0, 2, 5, 1)]
    #[case::even_cell(1, 2, 4, 3)]
    #[case::one_more_source(1, 256, 257, 2)]
    fn test_find_center(
        #[case] index: u32,
        #[case] target: u32,
        #[case] source: u32,
        #[case] expected: u32,
    ) {
        // Act
        let actual = find_center(index, target, source);

        // Assert
        assert_eq!(actual, expected);
    }
}
