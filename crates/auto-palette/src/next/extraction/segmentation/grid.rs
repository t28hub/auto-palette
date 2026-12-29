use std::{num::NonZeroU32, ops::Range};

use crate::next::{image::Size, math::Vector};

/// An image split into columns and rows of cells of about the same size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Grid {
    /// The size of the image.
    size: Size,
    /// The number of columns and rows of cells, each from 1 to the matching side of `size`.
    cells: Size,
}

impl Grid {
    /// Fits a grid of at most `max_cells` cells over an image, keeping the aspect ratio.
    ///
    /// # Arguments
    /// * `size` - The size of the image, with at least one pixel.
    /// * `max_cells` - The largest number of cells.
    ///
    /// # Returns
    /// The grid, with a cell for each pixel if the image has at most `max_cells` pixels.
    pub(super) fn fit(size: Size, max_cells: NonZeroU32) -> Self {
        Self {
            size,
            cells: size.fit(max_cells),
        }
    }

    /// Returns the size of the image.
    ///
    /// # Returns
    /// The width and height of the image in pixels.
    pub(super) const fn size(self) -> Size {
        self.size
    }

    /// Returns the number of cells.
    ///
    /// # Returns
    /// The number of columns times the number of rows.
    pub(super) const fn cell_count(self) -> usize {
        self.cells.pixel_count()
    }

    /// Returns the pixels at the centers of the cells.
    ///
    /// # Returns
    /// The index of each center pixel, row by row.
    pub(super) fn centers(self) -> impl Iterator<Item = usize> {
        let Self { size, cells } = self;
        let width = size.width as usize;
        (0..cells.height).flat_map(move |row| {
            let y = cell_center(row, cells.height, size.height) as usize;
            (0..cells.width).map(move |column| {
                let x = cell_center(column, cells.width, size.width) as usize;
                y * width + x
            })
        })
    }

    /// Finds the pixel nearest to the center of each cell among the pixels that pass a test.
    ///
    /// # Arguments
    /// * `is_candidate` - Whether the pixel at an index, row by row, can be chosen.
    ///
    /// # Returns
    /// The index of the chosen pixel of each cell that has one, row by row.
    pub(super) fn find_nearest_to_centers(
        self,
        is_candidate: impl Fn(usize) -> bool,
    ) -> Vec<usize> {
        let mut nearest = Vec::with_capacity(self.cell_count());
        for row in 0..self.cells.height {
            for column in 0..self.cells.width {
                nearest.extend(self.find_nearest_in_cell(column, row, &is_candidate));
            }
        }
        nearest
    }

    /// Finds the pixel nearest to the center of a cell among the pixels that pass a test.
    ///
    /// # Arguments
    /// * `column` - The column of the cell.
    /// * `row` - The row of the cell.
    /// * `is_candidate` - Whether the pixel at an index, row by row, can be chosen.
    ///
    /// # Returns
    /// The index of the chosen pixel, or `None` if no pixel passes.
    fn find_nearest_in_cell(
        self,
        column: u32,
        row: u32,
        is_candidate: impl Fn(usize) -> bool,
    ) -> Option<usize> {
        let Self { size, cells } = self;
        let width = size.width as usize;
        let center_column = cell_center(column, cells.width, size.width) as usize;
        let center_row = cell_center(row, cells.height, size.height) as usize;
        let center = center_row * width + center_column;
        // The pixel that contains the center is among the nearest, and wins ties.
        if is_candidate(center) {
            return Some(center);
        }

        let [cell_width, cell_height] = self.cell_size().0;
        let center_x = (f64::from(column) + 0.5) * cell_width;
        let center_y = (f64::from(row) + 0.5) * cell_height;
        let columns = cell_span(column, cells.width, size.width);
        let mut nearest = None;
        for y in cell_span(row, cells.height, size.height) {
            let dy = f64::from(y) + 0.5 - center_y;
            for x in columns.clone() {
                let index = y as usize * width + x as usize;
                if !is_candidate(index) {
                    continue;
                }
                let dx = f64::from(x) + 0.5 - center_x;
                let distance = dx * dx + dy * dy;
                if nearest.is_none_or(|(shortest, _)| distance < shortest) {
                    nearest = Some((distance, index));
                }
            }
        }
        nearest.map(|(_, index)| index)
    }

    /// Returns the pixels within one cell of some coordinates along each axis.
    ///
    /// # Arguments
    /// * `coordinates` - The x and y at the middle of the window, in pixels, inside the image.
    ///
    /// # Returns
    /// The indices of the pixels inside the image, row by row.
    pub(super) fn window(self, coordinates: Vector<2>) -> impl Iterator<Item = usize> {
        let [x, y] = coordinates.0;
        let [across, down] = self.cell_size().0;
        let Self { size, .. } = self;
        let columns = span(x, across, size.width);
        let rows = span(y, down, size.height);
        let width = size.width as usize;
        rows.flat_map(move |row| {
            let start = row as usize * width;
            columns.clone().map(move |column| start + column as usize)
        })
    }

    /// Computes the size of a cell in pixels.
    ///
    /// # Returns
    /// The width and height of each cell, which can be fractional.
    fn cell_size(self) -> Vector<2> {
        let Self { size, cells } = self;
        let width = f64::from(size.width) / f64::from(cells.width);
        let height = f64::from(size.height) / f64::from(cells.height);
        Vector([width, height])
    }
}

/// Computes the pixel that contains the center of a grid cell along one side.
///
/// # Arguments
/// * `index` - The index of the cell.
/// * `cells` - The number of cells along the side.
/// * `pixels` - The number of pixels along the same side.
///
/// # Returns
/// The index of the pixel that contains the center of the cell.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the center of a cell is below `pixels`"
)]
fn cell_center(index: u32, cells: u32, pixels: u32) -> u32 {
    // Lengths are in units of `1 / (2 * cells)` pixels to stay in integers, and can take 65 bits.
    let center = (2 * u128::from(index) + 1) * u128::from(pixels);
    let pixel_size = 2 * u128::from(cells);
    (center / pixel_size) as u32
}

/// Computes the pixels whose centers lie in a grid cell along one side.
///
/// # Arguments
/// * `index` - The index of the cell.
/// * `cells` - The number of cells along the side.
/// * `pixels` - The number of pixels along the same side.
///
/// # Returns
/// The pixels of the cell, which include the one that contains its center.
fn cell_span(index: u32, cells: u32, pixels: u32) -> Range<u32> {
    cell_start(index, cells, pixels)..cell_start(index + 1, cells, pixels)
}

/// Computes the first pixel whose center lies in a grid cell along one side.
///
/// # Arguments
/// * `index` - The index of the cell, up to `cells` for the end of the side.
/// * `cells` - The number of cells along the side.
/// * `pixels` - The number of pixels along the same side.
///
/// # Returns
/// The index of the first pixel `k` with `k + 0.5` at or after `index * pixels / cells`.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the start of a cell is at most `pixels`"
)]
fn cell_start(index: u32, cells: u32, pixels: u32) -> u32 {
    // Lengths are in units of `1 / (2 * cells)` pixels to stay in integers, and can take 65 bits.
    let start = 2 * u128::from(index) * u128::from(pixels);
    let half_pixel_size = u128::from(cells);
    let pixel_size = 2 * half_pixel_size;
    // A pixel center is half a pixel after the pixel starts. Only the first cell saturates.
    start.saturating_sub(half_pixel_size).div_ceil(pixel_size) as u32
}

/// Computes the pixels within a distance of a coordinate along one side.
///
/// # Arguments
/// * `center` - The coordinate at the middle, in pixels, inside the side.
/// * `radius` - How far the pixels extend to each side, in pixels.
/// * `pixels` - The number of pixels along the side.
///
/// # Returns
/// The pixels from `center - radius` to `center + radius`, inside the side.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "both ends are between 0 and `pixels`"
)]
fn span(center: f64, radius: f64, pixels: u32) -> Range<u32> {
    let start = (center - radius).ceil().max(0.0) as u32;
    let end = ((center + radius).floor() + 1.0).min(f64::from(pixels)) as u32;
    start..end
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[test]
    fn test_fit() {
        // Act
        let actual = Grid::fit(Size::new(4, 4), NonZeroU32::new(4).unwrap());

        // Assert
        let expected = Grid {
            size: Size::new(4, 4),
            cells: Size::new(2, 2),
        };
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_cell_count() {
        // Arrange
        let grid = Grid {
            size: Size::new(6, 4),
            cells: Size::new(3, 2),
        };

        // Act
        let actual = grid.cell_count();

        // Assert
        assert_eq!(actual, 6);
    }

    #[rstest]
    #[case::every_pixel(Size::new(4, 4), Size::new(4, 4), vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15])]
    #[case::half(Size::new(4, 4), Size::new(2, 2), vec![5, 7, 13, 15])]
    #[case::one_row(Size::new(4, 1), Size::new(1, 1), vec![2])]
    fn test_centers(#[case] size: Size, #[case] cells: Size, #[case] expected: Vec<usize>) {
        // Act
        let actual: Vec<usize> = Grid { size, cells }.centers().collect();

        // Assert
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case::every_pixel(&[], vec![5, 7, 13, 15])]
    #[case::off_center(&[5], vec![0, 7, 13, 15])]
    #[case::empty_cell(&[0, 1, 4, 5], vec![7, 13, 15])]
    fn test_find_nearest_to_centers(#[case] rejected: &[usize], #[case] expected: Vec<usize>) {
        // Arrange
        let grid = Grid {
            size: Size::new(4, 4),
            cells: Size::new(2, 2),
        };

        // Act
        let actual = grid.find_nearest_to_centers(|index| !rejected.contains(&index));

        // Assert
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_find_nearest_to_centers_measures_from_center_of_cell() {
        // Arrange
        // The center is the corner of pixels 14, 15, 20, and 21, so 14 is nearer than 22.
        let grid = Grid {
            size: Size::new(6, 6),
            cells: Size::new(1, 1),
        };

        // Act
        let actual = grid.find_nearest_to_centers(|index| [14, 22].contains(&index));

        // Assert
        assert_eq!(actual, [14]);
    }

    #[test]
    fn test_window() {
        // Arrange
        let grid = Grid {
            size: Size::new(3, 3),
            cells: Size::new(3, 3),
        };

        // Act
        let actual: Vec<usize> = grid.window(Vector([0.0, 0.0])).collect();

        // Assert
        assert_eq!(actual, vec![0, 1, 3, 4]);
    }

    #[test]
    fn test_cell_size() {
        // Arrange
        let grid = Grid {
            size: Size::new(5, 3),
            cells: Size::new(2, 1),
        };

        // Act
        let actual = grid.cell_size();

        // Assert
        assert_eq!(actual, Vector([2.5, 3.0]));
    }

    #[rstest]
    #[case::three_into_one(0, 1, 3, 1)]
    #[case::four_into_two_first(0, 2, 4, 1)]
    #[case::four_into_two_second(1, 2, 4, 3)]
    #[case::largest_side((1 << 31) + 1, (1 << 31) + 2, u32::MAX, u32::MAX - 1)]
    fn test_cell_center(
        #[case] index: u32,
        #[case] cells: u32,
        #[case] pixels: u32,
        #[case] expected: u32,
    ) {
        // Act
        let actual = cell_center(index, cells, pixels);

        // Assert
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case::three_into_one(0, 1, 3, 0..3)]
    #[case::four_into_three_first(0, 3, 4, 0..1)]
    #[case::four_into_three_second(1, 3, 4, 1..3)]
    #[case::four_into_three_last(2, 3, 4, 3..4)]
    #[case::largest_side((1 << 31) + 1, (1 << 31) + 2, u32::MAX, (u32::MAX - 2)..u32::MAX)]
    fn test_cell_span(
        #[case] index: u32,
        #[case] cells: u32,
        #[case] pixels: u32,
        #[case] expected: Range<u32>,
    ) {
        // Act
        let actual = cell_span(index, cells, pixels);

        // Assert
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_cell_span_holds_cell_center() {
        // Act
        let mut misses = Vec::new();
        for pixels in 1..=64 {
            for cells in 1..=pixels {
                for index in 0..cells {
                    let center = cell_center(index, cells, pixels);
                    if !cell_span(index, cells, pixels).contains(&center) {
                        misses.push((index, cells, pixels));
                    }
                }
            }
        }

        // Assert
        assert_eq!(misses, []);
    }

    #[rstest]
    #[case::inside(5.0, 2.0, 10, 3..8)]
    #[case::before_start(1.0, 2.0, 4, 0..4)]
    #[case::after_end(3.0, 2.0, 4, 1..4)]
    #[case::fractional(2.5, 1.5, 10, 1..5)]
    #[case::largest_side(f64::from(u32::MAX - 1), 2.0, u32::MAX, (u32::MAX - 3)..u32::MAX)]
    fn test_span(
        #[case] center: f64,
        #[case] radius: f64,
        #[case] pixels: u32,
        #[case] expected: Range<u32>,
    ) {
        // Act
        let actual = span(center, radius, pixels);

        // Assert
        assert_eq!(actual, expected);
    }
}
