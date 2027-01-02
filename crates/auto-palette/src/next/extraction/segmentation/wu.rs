use std::num::NonZeroU32;

use rustc_hash::FxHashMap;

use crate::next::{
    color::{AlphaColor, Color},
    extraction::{centroid::Centroid, point::Point, segmentation::SegmentId},
    image::ImageBuf,
    math::Vector,
};

/// The number of bins on each axis of the histogram.
///
/// Fine enough that two colors in one cell look the same, at most 0.015 apart in ΔEOKr2.
const BINS: usize = 128;

/// Wu's color quantization, which splits the colors of an image into boxes.
///
/// From ["Efficient Statistical Computations for Optimal Color Quantization"](https://doi.org/10.1016/B978-0-08-050754-5.50035-9)
/// (Wu, Graphics Gems II, 1991).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Wu {
    /// The largest number of segments.
    segments: NonZeroU32,
}

impl Wu {
    /// The default for `segments`.
    const DEFAULT_SEGMENTS: NonZeroU32 = NonZeroU32::new(128).unwrap();

    /// Assigns each pixel of `image` to a segment.
    ///
    /// # Arguments
    /// * `image` - The image to split, with at least one opaque pixel.
    ///
    /// # Returns
    /// The segment of each pixel, row by row, or `None` for a transparent pixel. The numbers run
    /// from 0 without gaps.
    pub(crate) fn label(&self, image: &ImageBuf<AlphaColor<Color>>) -> Vec<Option<SegmentId>> {
        let points = Point::<3>::of_pixels(image);
        let boxes = self.split(collect_cells(&points));

        let mut segments = FxHashMap::default();
        for (id, color_box) in (0..).zip(boxes) {
            for cell in color_box.cells {
                segments.insert(cell.bins, SegmentId::new(id));
            }
        }

        points
            .iter()
            .map(|point| {
                if point.is_weightless() {
                    return None;
                }
                segments.get(&bins_of(point.vector())).copied()
            })
            .collect()
    }

    /// Splits cells into boxes, always cutting the box with the largest error.
    ///
    /// # Arguments
    /// * `cells` - The cells to split.
    ///
    /// # Returns
    /// The boxes, fewer than the number of segments if each one is down to a single cell.
    fn split(&self, cells: Vec<Cell>) -> Vec<ColorBox> {
        let count = self.segments.get() as usize;
        let mut boxes = vec![ColorBox::of_cells(cells)];
        while boxes.len() < count {
            let largest = (0..boxes.len())
                .filter(|&index| boxes[index].cells.len() > 1)
                .max_by(|&index, &other| boxes[index].error.total_cmp(&boxes[other].error));
            let Some(index) = largest else {
                break;
            };

            let (lower, upper) = boxes.swap_remove(index).cut();
            boxes.push(lower);
            boxes.push(upper);
        }
        boxes
    }
}

impl Default for Wu {
    fn default() -> Self {
        Self {
            segments: Self::DEFAULT_SEGMENTS,
        }
    }
}

/// The pixels in one cell of the histogram.
#[derive(Debug, Clone, Copy)]
struct Cell {
    /// The bin on each axis.
    bins: [usize; 3],
    /// The mean color of the pixels.
    centroid: Centroid<3>,
    /// The weighted sum of the squared lengths of the colors, to compute the error of a box.
    squares: f64,
}

/// A box of cells, which becomes a segment.
#[derive(Debug, Clone)]
struct ColorBox {
    /// The cells with pixels in the box.
    cells: Vec<Cell>,
    /// The weighted sum of the squared distances from the colors to their mean.
    error: f64,
}

impl ColorBox {
    /// Creates a box from its cells.
    ///
    /// # Arguments
    /// * `cells` - The cells with pixels in the box, at least one.
    ///
    /// # Returns
    /// The box of the given cells.
    fn of_cells(cells: Vec<Cell>) -> Self {
        let mut centroid = Centroid::default();
        let mut squares = 0.0;
        for cell in &cells {
            centroid.merge(cell.centroid);
            squares += cell.squares;
        }

        let mean = centroid.point().expect("a box has pixels");
        let error = squares - mean.weight() * squared_length(mean.vector());
        Self { cells, error }
    }

    /// Cuts the box in two where the error falls the most.
    ///
    /// # Returns
    /// The boxes below and above the cut.
    fn cut(self) -> (Self, Self) {
        let (axis, bin) = self.find_cut();
        let (lower, upper) = self
            .cells
            .into_iter()
            .partition(|cell| cell.bins[axis] < bin);
        (Self::of_cells(lower), Self::of_cells(upper))
    }

    /// Finds the cut that lowers the error the most.
    ///
    /// # Returns
    /// The axis to cut, and the first bin above the cut.
    fn find_cut(&self) -> (usize, usize) {
        let mut cut = (0, 0);
        let mut largest = f64::NEG_INFINITY;
        for axis in 0..3 {
            // The mean color of the cells in each bin along the axis.
            let mut centroids = [Centroid::default(); BINS];
            for cell in &self.cells {
                centroids[cell.bins[axis]].merge(cell.centroid);
            }

            // Each bin with all the bins above it.
            let mut uppers = centroids;
            for bin in (1..BINS).rev() {
                uppers[bin - 1].merge(uppers[bin]);
            }

            let mut lower = Centroid::default();
            for bin in 1..BINS {
                lower.merge(centroids[bin - 1]);
                let (Some(below), Some(above)) = (lower.point(), uppers[bin].point()) else {
                    continue;
                };

                let decrease = measure_error_decrease(below, above);
                if decrease > largest {
                    largest = decrease;
                    cut = (axis, bin);
                }
            }
        }
        cut
    }
}

/// Measures how much the error falls when a box is cut in two.
///
/// # Arguments
/// * `below` - The mean color below the cut.
/// * `above` - The mean color above the cut.
///
/// # Returns
/// The error of the box less the errors of its two parts.
fn measure_error_decrease(below: Point<3>, above: Point<3>) -> f64 {
    // The same as subtracting the errors, but needs only the means and the weights.
    let distance_squared = below.distance_squared(above);
    let weight = below.weight() + above.weight();
    below.weight() * above.weight() / weight * distance_squared
}

/// Collects the pixels of similar colors into cells.
///
/// # Arguments
/// * `points` - The color of each pixel, weighted by its opacity.
///
/// # Returns
/// The cells with pixels that count.
fn collect_cells(points: &[Point<3>]) -> Vec<Cell> {
    let mut indices: FxHashMap<[usize; 3], usize> = FxHashMap::default();
    let mut cells: Vec<Cell> = Vec::new();
    for &point in points {
        if point.is_weightless() {
            continue;
        }

        let bins = bins_of(point.vector());
        let index = *indices.entry(bins).or_insert_with(|| {
            cells.push(Cell {
                bins,
                centroid: Centroid::default(),
                squares: 0.0,
            });
            cells.len() - 1
        });
        let cell = &mut cells[index];
        cell.centroid.add(point);
        cell.squares += point.weight() * squared_length(point.vector());
    }
    cells
}

/// Finds the bin of a color on each axis.
///
/// # Arguments
/// * `vector` - The L, a, and b of the color.
///
/// # Returns
/// The bins for L, a, and b.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the ratio is clamped to 0.0 to 1.0"
)]
fn bins_of(vector: Vector<3>) -> [usize; 3] {
    // The range of L, a, and b over all 8-bit sRGB colors.
    // Neither end is a single color, since each axis has its own lowest and highest color.
    //
    // L of #000000, a of #00ff00, and b of #0000ff.
    const MIN: [f64; 3] = [0.0, -0.233_887_4, -0.311_528_15];
    // L of #ffffff, a of #ff00e0, and b of #ffff00.
    const MAX: [f64; 3] = [1.0, 0.276_216_4, 0.198_569_72];

    std::array::from_fn(|axis| {
        let ratio = (vector.0[axis] - MIN[axis]) / (MAX[axis] - MIN[axis]);
        let bin = (ratio.clamp(0.0, 1.0) * BINS as f64) as usize;
        bin.min(BINS - 1)
    })
}

/// Computes the squared length of a vector.
///
/// # Arguments
/// * `vector` - The vector.
///
/// # Returns
/// The sum of the squares of its components.
fn squared_length(vector: Vector<3>) -> f64 {
    vector.0.iter().map(|value| value * value).sum()
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;
    use crate::next::{
        image::Size,
        testing::{
            color::{BLACK, WHITE, color, gray},
            extraction::{image, point},
        },
    };

    /// Creates Wu's quantization into at most `segments` segments.
    fn wu(segments: u32) -> Wu {
        Wu {
            segments: NonZeroU32::new(segments).unwrap(),
        }
    }

    #[test]
    fn test_label_groups_colors_across_the_image() {
        // Arrange
        // Black and white in a checkerboard, so neither color is connected.
        let image = image(&[[Some(BLACK), Some(WHITE)], [Some(WHITE), Some(BLACK)]]);

        // Act
        let actual = wu(2).label(&image);

        // Assert
        assert_ne!(actual[0], actual[1]);
        assert_eq!(actual, [actual[0], actual[1], actual[1], actual[0]]);
    }

    #[test]
    fn test_label_keeps_one_color_together() {
        // Arrange
        let image = image(&[[Some(BLACK); 3]]);

        // Act
        let actual = wu(2).label(&image);

        // Assert
        assert_eq!(actual, [Some(SegmentId::new(0)); 3]);
    }

    #[test]
    fn test_label_skips_transparent_pixels() {
        // Arrange
        let image = image(&[[Some(BLACK), None]]);

        // Act
        let actual = wu(2).label(&image);

        // Assert
        assert_eq!(actual, [Some(SegmentId::new(0)), None]);
    }

    #[rstest]
    #[case::l(color(0.4, 0.0, 0.0), color(0.6, 0.0, 0.0))]
    #[case::a(color(0.5, -0.1, 0.0), color(0.5, 0.1, 0.0))]
    #[case::b(color(0.5, 0.0, -0.1), color(0.5, 0.0, 0.1))]
    fn test_label_splits_on_each_axis(#[case] lower: Color, #[case] upper: Color) {
        // Arrange
        let image = image(&[[Some(lower), Some(upper), Some(lower)]]);

        // Act
        let actual = wu(2).label(&image);

        // Assert
        assert_ne!(actual[0], actual[1]);
        assert_eq!(actual[0], actual[2]);
    }

    #[test]
    fn test_label_cuts_box_with_largest_error() {
        // Arrange
        // The first cut leaves two pairs, and the lighter pair is farther apart.
        let image = image(&[[0.0, 0.2, 0.7, 1.0].map(|l| Some(gray(l)))]);

        // Act
        let actual = wu(3).label(&image);

        // Assert
        assert_eq!(actual[0], actual[1]);
        assert_ne!(actual[2], actual[3]);
    }

    #[rstest]
    #[case::opaque(1.0, [true, false])]
    #[case::faint(0.1, [false, true])]
    fn test_label_weighs_colors_by_opacity(#[case] alpha: f64, #[case] expected: [bool; 2]) {
        // Arrange
        // The middle gray is closer to black, but a faint white pulls less than black.
        let pixels = vec![
            AlphaColor::opaque(BLACK),
            AlphaColor::opaque(gray(0.45)),
            AlphaColor::new(WHITE, alpha).unwrap(),
        ];
        let image = ImageBuf::new(Size::new(3, 1), pixels);

        // Act
        let actual = wu(2).label(&image);

        // Assert
        let is_with_black = actual[1] == actual[0];
        let is_with_white = actual[1] == actual[2];
        assert_eq!([is_with_black, is_with_white], expected);
    }

    #[test]
    fn test_measure_error_decrease() {
        // Arrange
        let below = point([0.0, 0.0, 0.0], 1.0);
        let above = point([0.5, 0.0, 0.0], 3.0);

        // Act
        let actual = measure_error_decrease(below, above);

        // Assert
        // The mean is 0.375 away from `below` and 0.125 from `above`: 0.375² + 3 × 0.125².
        assert_eq!(actual, 0.1875);
    }

    #[rstest]
    #[case::below([-1.0, -1.0, -1.0], [0, 0, 0])]
    #[case::above([2.0, 1.0, 1.0], [127, 127, 127])]
    fn test_bins_of_color_out_of_range(#[case] lab: [f64; 3], #[case] expected: [usize; 3]) {
        // Act
        let actual = bins_of(Vector(lab));

        // Assert
        assert_eq!(actual, expected);
    }
}
