use crate::next::image::Size;

/// Returns the pixels at the centers of the cells of a grid.
///
/// # Arguments
/// * `size` - The size of the image, with at least one pixel.
/// * `grid` - The number of columns and rows, each from 1 to the matching side of `size`.
///
/// # Returns
/// The index of each center pixel, row by row.
pub(super) fn grid_centers(size: Size, grid: Size) -> impl Iterator<Item = usize> {
    let width = size.width as usize;
    (0..grid.height).flat_map(move |row| {
        let y = cell_center(row, grid.height, size.height) as usize;
        (0..grid.width).map(move |column| {
            let x = cell_center(column, grid.width, size.width) as usize;
            y * width + x
        })
    })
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
fn cell_center(index: u32, cells: u32, pixels: u32) -> u32 {
    ((2 * u64::from(index) + 1) * u64::from(pixels) / (2 * u64::from(cells))) as u32
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::every_pixel(Size::new(4, 4), Size::new(4, 4), vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15])]
    #[case::half(Size::new(4, 4), Size::new(2, 2), vec![5, 7, 13, 15])]
    #[case::one_row(Size::new(4, 1), Size::new(1, 1), vec![2])]
    fn test_grid_centers(#[case] size: Size, #[case] grid: Size, #[case] expected: Vec<usize>) {
        // Act
        let actual: Vec<usize> = grid_centers(size, grid).collect();

        // Assert
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case::three_into_one(0, 1, 3, 1)]
    #[case::four_into_two_first(0, 2, 4, 1)]
    #[case::four_into_two_second(1, 2, 4, 3)]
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
}
