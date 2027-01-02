use std::num::NonZeroU32;

use crate::next::{
    color::{AlphaColor, Color},
    extraction::{
        centroid::Centroid,
        point::Point,
        segmentation::{SegmentId, compactness, grid::Grid},
    },
    image::{ImageBuf, Position, Size},
    math::Vector,
};

/// Simple Linear Iterative Clustering, which moves centers from a grid like local k-means.
///
/// From "SLIC Superpixels Compared to State-of-the-art Superpixel Methods" (TPAMI 2012).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Slic {
    /// The number of segments to aim for.
    segments: NonZeroU32,
    /// How much distance counts against color difference.
    compactness: f64,
    /// The largest number of iterations.
    max_iterations: NonZeroU32,
}

impl Slic {
    /// The default for `segments`.
    const DEFAULT_SEGMENTS: NonZeroU32 = NonZeroU32::new(128).unwrap();

    /// The default for `compactness`.
    const DEFAULT_COMPACTNESS: f64 = 0.1;

    /// The default for `max_iterations`.
    const DEFAULT_MAX_ITERATIONS: NonZeroU32 = NonZeroU32::new(10).unwrap();

    /// Creates SLIC with the given options.
    ///
    /// # Arguments
    /// * `segments` - The number of segments to aim for.
    /// * `compactness` - How much distance counts against color difference.
    /// * `max_iterations` - The largest number of iterations.
    ///
    /// # Returns
    /// SLIC, or `None` if `compactness` is negative or not finite.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "called by the builder, which is not implemented yet"
        )
    )]
    pub(crate) fn new(
        segments: NonZeroU32,
        compactness: f64,
        max_iterations: NonZeroU32,
    ) -> Option<Self> {
        if !compactness::is_valid(compactness) {
            return None;
        }
        Some(Self {
            segments,
            compactness,
            max_iterations,
        })
    }

    /// Assigns each pixel of `image` to a segment.
    ///
    /// # Arguments
    /// * `image` - The image to split, with at least one opaque pixel.
    ///
    /// # Returns
    /// The segment of each pixel, row by row, or `None` for a transparent pixel. The numbers can
    /// have gaps.
    pub(crate) fn label(&self, image: &ImageBuf<AlphaColor<Color>>) -> Vec<Option<SegmentId>> {
        let size = image.size();
        let grid = Grid::fit(size, self.segments);
        let scale = compactness::scale(self.compactness, size, grid.cell_count());
        let points = Point::<5>::of_pixels(image, scale);
        let mut centers = place_centers(&points, grid);

        let mut labels = vec![None; points.len()];
        assign(&points, grid, &centers, &mut labels);
        for _ in 1..self.max_iterations.get() {
            move_centers(&points, size, &labels, &mut centers);
            let changed = assign(&points, grid, &centers, &mut labels);
            if !changed {
                break;
            }
        }
        labels
    }
}

impl Default for Slic {
    fn default() -> Self {
        Self {
            segments: Self::DEFAULT_SEGMENTS,
            compactness: Self::DEFAULT_COMPACTNESS,
            max_iterations: Self::DEFAULT_MAX_ITERATIONS,
        }
    }
}

/// The center of a segment, which the pixels in its window can join.
#[derive(Debug, Clone, Copy)]
struct Center {
    /// The mean point of the pixels in the segment, with colors and positions scaled.
    point: Point<5>,
    /// The mean x and y of the pixels in the segment, in pixels.
    coordinates: Vector<2>,
}

/// Places a center at each opaque grid center, then at each opaque pixel outside their windows.
///
/// # Arguments
/// * `points` - The point of each pixel, with colors and positions scaled.
/// * `grid` - The grid of cells over the image.
///
/// # Returns
/// The centers, those on the grid first.
fn place_centers(points: &[Point<5>], grid: Grid) -> Vec<Center> {
    let mut centers = Vec::new();
    let mut reached = vec![false; points.len()];
    let seeds = grid
        .centers()
        .filter(|&index| !points[index].is_weightless());
    for index in seeds {
        add_center(index, points, grid, &mut centers, &mut reached);
    }

    // Pixels whose nearby grid centers are transparent get centers of their own.
    for index in 0..points.len() {
        if reached[index] || points[index].is_weightless() {
            continue;
        }
        add_center(index, points, grid, &mut centers, &mut reached);
    }
    centers
}

/// Adds a center at a pixel and marks the pixels in its window.
///
/// # Arguments
/// * `index` - The index of the pixel, row by row.
/// * `points` - The point of each pixel, with colors and positions scaled.
/// * `grid` - The grid of cells over the image.
/// * `centers` - The centers placed so far.
/// * `reached` - Whether each pixel is in the window of some center.
fn add_center(
    index: usize,
    points: &[Point<5>],
    grid: Grid,
    centers: &mut Vec<Center>,
    reached: &mut [bool],
) {
    let center = Center {
        point: points[index],
        coordinates: coordinates_of(index, grid.size()),
    };
    for pixel in grid.window(center.coordinates) {
        reached[pixel] = true;
    }
    centers.push(center);
}

/// Assigns each opaque pixel in the window of a center to the closest such center.
///
/// # Arguments
/// * `points` - The point of each pixel, with colors and positions scaled.
/// * `grid` - The grid of cells over the image.
/// * `centers` - The centers of the segments.
/// * `labels` - The segment of each pixel, numbered by its center, kept for a pixel in no window.
///
/// # Returns
/// `true` if any label changed.
fn assign(
    points: &[Point<5>],
    grid: Grid,
    centers: &[Center],
    labels: &mut [Option<SegmentId>],
) -> bool {
    let mut nearest_centers = vec![None; points.len()];
    for (id, center) in (0..).zip(centers) {
        let opaque = grid
            .window(center.coordinates)
            .filter(|&index| !points[index].is_weightless());
        // `for_each` runs faster than `for` over nested ranges.
        opaque.for_each(|index| {
            let distance_squared = center.point.distance_squared(points[index]);
            if nearest_centers[index].is_none_or(|(shortest, _)| distance_squared < shortest) {
                nearest_centers[index] = Some((distance_squared, SegmentId::new(id)));
            }
        });
    }

    // Writes after all windows, so a pixel that ends on its old center is no change.
    let mut changed = false;
    for (label, nearest) in labels.iter_mut().zip(nearest_centers) {
        let Some((_, id)) = nearest else {
            continue;
        };
        if *label != Some(id) {
            *label = Some(id);
            changed = true;
        }
    }
    changed
}

/// Moves each center to the mean of its pixels, leaving a center without pixels in place.
///
/// # Arguments
/// * `points` - The point of each pixel, with colors and positions scaled.
/// * `size` - The size of the image.
/// * `labels` - The segment of each pixel, numbered by its center.
/// * `centers` - The centers to move.
fn move_centers(
    points: &[Point<5>],
    size: Size,
    labels: &[Option<SegmentId>],
    centers: &mut [Center],
) {
    let mut means = vec![(Centroid::default(), Centroid::default()); centers.len()];
    for (index, &label) in labels.iter().enumerate() {
        let Some(id) = label else {
            continue;
        };
        let point = points[index];
        let (mean, coordinate_mean) = &mut means[id.index()];
        mean.add(point);
        coordinate_mean.add(Point::of_vector(
            coordinates_of(index, size),
            point.weight(),
        ));
    }

    for (center, (mean, coordinate_mean)) in centers.iter_mut().zip(means) {
        let (Some(point), Some(coordinates)) = (mean.point(), coordinate_mean.point()) else {
            continue;
        };
        *center = Center {
            point,
            coordinates: coordinates.vector(),
        };
    }
}

/// Converts the index of a pixel to its x and y.
///
/// # Arguments
/// * `index` - The index of the pixel, row by row.
/// * `size` - The size of the image.
///
/// # Returns
/// The x and y of the pixel, in pixels.
fn coordinates_of(index: usize, size: Size) -> Vector<2> {
    let Position { x, y } = size.position_of(index);
    Vector([f64::from(x), f64::from(y)])
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;
    use crate::next::testing::{
        color::{BLACK, WHITE},
        extraction::{image, point},
    };

    /// Creates SLIC that aims for `segments` segments.
    fn slic(segments: u32) -> Slic {
        Slic {
            segments: NonZeroU32::new(segments).unwrap(),
            ..Slic::default()
        }
    }

    #[test]
    fn test_new_accepts_valid_compactness() {
        // Act
        let actual = Slic::new(Slic::DEFAULT_SEGMENTS, 0.1, Slic::DEFAULT_MAX_ITERATIONS);

        // Assert
        assert!(actual.is_some());
    }

    #[test]
    fn test_new_rejects_invalid_compactness() {
        // Act
        let actual = Slic::new(Slic::DEFAULT_SEGMENTS, -0.1, Slic::DEFAULT_MAX_ITERATIONS);

        // Assert
        assert!(actual.is_none());
    }

    #[test]
    fn test_label_every_opaque_pixel() {
        // Arrange
        let image = image(&[[Some(BLACK), Some(WHITE), Some(BLACK)]; 3]);

        // Act
        let actual = slic(2).label(&image);

        // Assert
        assert!(actual.iter().all(Option::is_some));
    }

    #[test]
    fn test_label_skips_transparent_pixels() {
        // Arrange
        let image = image(&[[Some(BLACK), None]]);

        // Act
        let actual = slic(1).label(&image);

        // Assert
        assert_eq!(actual, [Some(SegmentId::new(0)), None]);
    }

    #[rstest]
    #[case::without_compactness(0.0)]
    #[case::default_compactness(Slic::DEFAULT_COMPACTNESS)]
    fn test_label_splits_by_color(#[case] compactness: f64) {
        // Arrange
        let image = image(&[[Some(BLACK), Some(BLACK), Some(WHITE), Some(WHITE)]; 2]);
        let slic = Slic {
            compactness,
            ..slic(2)
        };

        // Act
        let actual = slic.label(&image);

        // Assert
        let expected = [0, 0, 1, 1, 0, 0, 1, 1].map(|id| Some(SegmentId::new(id)));
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_label_splits_by_position_with_largest_compactness() {
        // Arrange: one color, so only positions tell the pixels apart.
        let image = image(&[[Some(BLACK); 6]]);
        let slic = Slic {
            compactness: f64::MAX,
            ..slic(2)
        };

        // Act
        let actual = slic.label(&image);

        // Assert
        let expected = [0, 0, 0, 1, 1, 1].map(|id| Some(SegmentId::new(id)));
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_label_pixels_outside_windows() {
        // Arrange: the grid centers 2 and 6 are transparent, and the ends are over a cell apart.
        let image = image(&[[Some(BLACK), None, None, None, None, None, None, Some(BLACK)]]);

        // Act
        let actual = slic(2).label(&image);

        // Assert
        let first = Some(SegmentId::new(0));
        let second = Some(SegmentId::new(1));
        assert_eq!(actual, [first, None, None, None, None, None, None, second]);
    }

    #[test]
    fn test_assign_first_center_on_tie() {
        // Arrange
        // The middle pixel is as near to the first center as to the second.
        let points = [0.0, 0.5, 1.0].map(|x| point([0.0, 0.0, 0.0, x, 0.0], 1.0));
        let size = Size::new(3, 1);
        let grid = Grid::fit(size, NonZeroU32::MIN);
        let centers = [0, 2].map(|index| Center {
            point: points[index],
            coordinates: coordinates_of(index, size),
        });
        let mut labels = [None; 3];

        // Act
        assign(&points, grid, &centers, &mut labels);

        // Assert
        let expected = [0, 0, 1].map(|id| Some(SegmentId::new(id)));
        assert_eq!(labels, expected);
    }
}
