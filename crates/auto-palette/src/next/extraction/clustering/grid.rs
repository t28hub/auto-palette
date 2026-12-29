use rustc_hash::FxHashMap;

use crate::next::math::Vector;

/// The largest cell position, small enough that rounding moves a position far less than one cell.
const MAX_POSITION: f64 = 4_294_967_296.0;

/// How much wider than the reach a cell is, well above the rounding of positions up to the largest.
const MARGIN: f64 = 1.0 + 16.0 * MAX_POSITION * f64::EPSILON;

/// Computes the cell of some coordinates.
///
/// # Arguments
/// * `coordinates` - The coordinates in the cell.
/// * `size` - The edge length of the cells, positive.
///
/// # Returns
/// The position of the cell that contains `coordinates`, in edge lengths along each axis.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a position is within `MAX_POSITION` of zero"
)]
fn cell_of<const N: usize>(coordinates: Vector<N>, size: f64) -> [i64; N] {
    coordinates.0.map(|value| (value / size).floor() as i64)
}

/// Indices placed in cells by their coordinates, for finding near indices in low dimensions.
#[derive(Debug)]
pub(super) struct Grid<const N: usize> {
    /// The edge length of the cells.
    size: f64,
    /// The indices in each cell.
    cells: FxHashMap<[i64; N], Vec<usize>>,
}

impl<const N: usize> Grid<N> {
    /// Creates an empty grid that finds the indices within a reach.
    ///
    /// # Arguments
    /// * `reach` - The distance within which `find_near` finds every index, positive.
    /// * `coordinates` - The coordinates to insert or look around, or a set that bounds them.
    ///
    /// # Returns
    /// A grid with no indices, its cells wide enough that every position stays exact.
    pub(super) fn new(reach: f64, coordinates: impl IntoIterator<Item = Vector<N>>) -> Self {
        let mut extent: f64 = 0.0;
        for vector in coordinates {
            for value in vector.0 {
                extent = extent.max(value.abs());
            }
        }
        let size = reach.max(extent / MAX_POSITION) * MARGIN;
        Self {
            size,
            cells: FxHashMap::default(),
        }
    }

    /// Inserts an index at some coordinates.
    ///
    /// # Arguments
    /// * `index` - The index to insert.
    /// * `coordinates` - The coordinates of the index.
    pub(super) fn insert(&mut self, index: usize, coordinates: Vector<N>) {
        let cell = cell_of(coordinates, self.size);
        self.cells.entry(cell).or_default().push(index);
    }

    /// Removes an index from some coordinates.
    ///
    /// # Arguments
    /// * `index` - The index to remove.
    /// * `coordinates` - The coordinates the index was inserted at.
    pub(super) fn remove(&mut self, index: usize, coordinates: Vector<N>) {
        let cell = cell_of(coordinates, self.size);
        let indices = self
            .cells
            .get_mut(&cell)
            .expect("an index is removed from where it was inserted");
        indices.retain(|&other| other != index);
    }

    /// Finds the indices in the cell of some coordinates and the cells around it.
    ///
    /// # Arguments
    /// * `coordinates` - The coordinates to look around.
    ///
    /// # Returns
    /// The indices, including every one within the reach of `coordinates`.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_possible_wrap,
        reason = "`N` is a small number of dimensions, and `offsets % 3` is at most 2"
    )]
    pub(super) fn find_near(&self, coordinates: Vector<N>) -> impl Iterator<Item = usize> + '_ {
        // 3^N cells grow fast, so higher dimensions need a search chosen by N, e.g. brute force.
        let center = cell_of(coordinates, self.size);
        // Each number from 0 to 3^N - 1 picks an offset of -1, 0, or 1 along each axis.
        (0..3_usize.pow(N as u32))
            .filter_map(move |mut offsets| {
                let mut cell = center;
                for position in &mut cell {
                    *position += (offsets % 3) as i64 - 1;
                    offsets /= 3;
                }
                self.cells.get(&cell)
            })
            .flatten()
            .copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cell_of_rounds_down() {
        // Act
        let actual = cell_of(Vector([0.05, -0.05, 0.15]), 0.1);

        // Assert
        assert_eq!(actual, [0, -1, 1]);
    }

    #[test]
    fn test_find_near_finds_indices_in_surrounding_cells() {
        // Arrange
        let mut grid = Grid::new(0.1, []);
        grid.insert(0, Vector([0.05, 0.05, 0.05]));
        grid.insert(1, Vector([-0.05, 0.15, 0.05]));
        grid.insert(2, Vector([0.25, 0.05, 0.05]));

        // Act
        let mut actual: Vec<usize> = grid.find_near(Vector([0.05, 0.05, 0.05])).collect();

        // Assert
        actual.sort_unstable();
        assert_eq!(actual, [0, 1]);
    }

    #[test]
    fn test_find_near_finds_diagonal_cells_in_two_dimensions() {
        // Arrange
        let mut grid = Grid::new(0.1, []);
        grid.insert(0, Vector([0.15, 0.15]));
        grid.insert(1, Vector([0.25, 0.05]));

        // Act
        let actual: Vec<usize> = grid.find_near(Vector([0.05, 0.05])).collect();

        // Assert
        assert_eq!(actual, [0]);
    }

    #[test]
    fn test_find_near_finds_indices_far_from_origin() {
        // Arrange
        let coordinates = Vector([2e9]);
        let mut grid = Grid::new(1e-10, [coordinates]);
        grid.insert(0, coordinates);

        // Act
        let actual: Vec<usize> = grid.find_near(coordinates).collect();

        // Assert
        assert_eq!(actual, [0]);
    }

    #[test]
    fn test_remove_removes_index() {
        // Arrange
        let mut grid = Grid::new(0.1, []);
        grid.insert(0, Vector([0.05, 0.05, 0.05]));
        grid.insert(1, Vector([0.05, 0.05, 0.05]));

        // Act
        grid.remove(0, Vector([0.05, 0.05, 0.05]));

        // Assert
        let actual: Vec<usize> = grid.find_near(Vector([0.05, 0.05, 0.05])).collect();
        assert_eq!(actual, [1]);
    }
}
