use std::{num::NonZeroU32, ops::Range};

use crate::next::{
    color::{AlphaColor, Color},
    extraction::{
        centroid::Centroid,
        point::Point,
        segmentation::{
            SegmentId,
            compactness::{self, position_scale},
            grid::grid_centers,
        },
    },
    image::{ImageBuf, Position, Size},
    math::{DistanceMetric, Vector},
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
    /// The segment of each pixel, row by row, or `None` for a transparent pixel. The numbers run
    /// from 0 without gaps.
    pub(crate) fn label(&self, image: &ImageBuf<AlphaColor<Color>>) -> Vec<Option<SegmentId>> {
        let size = image.size();
        let grid = size.fit(self.segments);
        let scale = position_scale(self.compactness, size, grid.pixel_count());
        let points = Point::of_pixels(image, scale);
        let reach = cell_size(size, grid);
        let mut centers = place_centers(&points, size, grid, reach);

        let mut labels = assign(&points, size, reach, &centers, &vec![None; points.len()]);
        for _ in 1..self.max_iterations.get() {
            move_centers(&points, size, &labels, &mut centers);
            let assigned = assign(&points, size, reach, &centers, &labels);
            if assigned == labels {
                break;
            }
            labels = assigned;
        }
        renumber(&labels, centers.len())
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

/// The center of a segment, which the pixels within its reach can join.
#[derive(Debug, Clone, Copy)]
struct Center {
    /// The mean color and scaled position of the pixels in the segment.
    point: Point<5>,
    /// The mean x and y of the pixels in the segment, in pixels.
    coordinates: Vector<2>,
}

/// Places a center at each opaque grid center, then at each opaque pixel out of their reach.
///
/// # Arguments
/// * `points` - The point of each pixel, with positions scaled.
/// * `size` - The size of the image.
/// * `grid` - The number of columns and rows of the grid.
/// * `reach` - How far a center reaches along each side, in pixels.
///
/// # Returns
/// The centers, those on the grid first.
fn place_centers(points: &[Point<5>], size: Size, grid: Size, reach: Vector<2>) -> Vec<Center> {
    let mut centers = Vec::new();
    let mut reached = vec![false; points.len()];
    let seeds = grid_centers(size, grid).filter(|&index| !points[index].is_weightless());
    for index in seeds {
        add_center(index, points, size, reach, &mut centers, &mut reached);
    }

    // Pixels whose nearby grid centers are transparent get centers of their own.
    for index in 0..points.len() {
        if reached[index] || points[index].is_weightless() {
            continue;
        }
        add_center(index, points, size, reach, &mut centers, &mut reached);
    }
    centers
}

/// Adds a center at a pixel and marks the pixels within its reach.
///
/// # Arguments
/// * `index` - The index of the pixel, row by row.
/// * `points` - The point of each pixel, with positions scaled.
/// * `size` - The size of the image.
/// * `reach` - How far a center reaches along each side, in pixels.
/// * `centers` - The centers placed so far.
/// * `reached` - Whether some center reaches each pixel.
fn add_center(
    index: usize,
    points: &[Point<5>],
    size: Size,
    reach: Vector<2>,
    centers: &mut Vec<Center>,
    reached: &mut [bool],
) {
    let center = Center {
        point: points[index],
        coordinates: coordinates_of(index, size),
    };
    for pixel in pixels_in_reach(center.coordinates, reach, size) {
        reached[pixel] = true;
    }
    centers.push(center);
}

/// Assigns each opaque pixel within reach of a center to the closest such center.
///
/// # Arguments
/// * `points` - The point of each pixel, with positions scaled.
/// * `size` - The size of the image.
/// * `reach` - How far a center reaches along each side, in pixels.
/// * `centers` - The centers of the segments.
/// * `labels` - The center of each pixel so far, kept for a pixel that no center reaches.
///
/// # Returns
/// The center of each pixel.
fn assign(
    points: &[Point<5>],
    size: Size,
    reach: Vector<2>,
    centers: &[Center],
    labels: &[Option<u32>],
) -> Vec<Option<u32>> {
    let mut assigned = labels.to_vec();
    let mut distances = vec![None; points.len()];
    for (id, center) in (0..).zip(centers) {
        let opaque = pixels_in_reach(center.coordinates, reach, size)
            .filter(|&index| !points[index].is_weightless());
        // `for_each` runs faster than `for` over nested ranges.
        opaque.for_each(|index| {
            let distance = center
                .point
                .distance(points[index], DistanceMetric::SquaredEuclidean);
            if distances[index].is_none_or(|nearest| distance < nearest) {
                distances[index] = Some(distance);
                assigned[index] = Some(id);
            }
        });
    }
    assigned
}

/// Moves each center to the mean of its pixels, leaving a center without pixels in place.
///
/// # Arguments
/// * `points` - The point of each pixel, with positions scaled.
/// * `size` - The size of the image.
/// * `labels` - The center of each pixel.
/// * `centers` - The centers to move.
fn move_centers(points: &[Point<5>], size: Size, labels: &[Option<u32>], centers: &mut [Center]) {
    let mut means = vec![(Centroid::default(), Centroid::default()); centers.len()];
    for (index, &label) in labels.iter().enumerate() {
        let Some(id) = label else {
            continue;
        };
        let point = points[index];
        let (mean, coordinate_mean) = &mut means[id as usize];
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

/// Numbers the segments from 0 without gaps, in the order their first pixels appear.
///
/// # Arguments
/// * `labels` - The center of each pixel.
/// * `count` - The number of centers.
///
/// # Returns
/// The segment of each pixel, row by row.
fn renumber(labels: &[Option<u32>], count: usize) -> Vec<Option<SegmentId>> {
    let mut ids = vec![None; count];
    let mut next = 0;
    labels
        .iter()
        .map(|&label| {
            let center = label? as usize;
            if ids[center].is_none() {
                ids[center] = Some(SegmentId::new(next));
                next += 1;
            }
            ids[center]
        })
        .collect()
}

/// Computes the size of a grid cell in pixels.
///
/// # Arguments
/// * `size` - The size of the image.
/// * `grid` - The number of columns and rows of the grid.
///
/// # Returns
/// The width and height of each cell, which can be fractional.
fn cell_size(size: Size, grid: Size) -> Vector<2> {
    let width = f64::from(size.width) / f64::from(grid.width);
    let height = f64::from(size.height) / f64::from(grid.height);
    Vector([width, height])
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

/// Returns the pixels within reach of some coordinates.
///
/// # Arguments
/// * `coordinates` - The x and y at the middle of the reach, in pixels.
/// * `reach` - How far the reach extends along each side, in pixels.
/// * `size` - The size of the image.
///
/// # Returns
/// The indices of the pixels inside the image, row by row.
fn pixels_in_reach(
    coordinates: Vector<2>,
    reach: Vector<2>,
    size: Size,
) -> impl Iterator<Item = usize> {
    let [x, y] = coordinates.0;
    let [across, down] = reach.0;
    let columns = span(x, across, size.width);
    let rows = span(y, down, size.height);
    let width = size.width as usize;
    rows.flat_map(move |row| {
        let start = row as usize * width;
        columns.clone().map(move |column| start + column as usize)
    })
}

/// Computes the pixels within reach of a coordinate along one side.
///
/// # Arguments
/// * `center` - The coordinate at the middle of the reach, in pixels.
/// * `reach` - How far the reach extends to each side, in pixels.
/// * `pixels` - The number of pixels along the side.
///
/// # Returns
/// The pixels from `center - reach` to `center + reach`, inside the side.
fn span(center: f64, reach: f64, pixels: u32) -> Range<u32> {
    let start = (center - reach).ceil().max(0.0) as u32;
    let end = ((center + reach).floor() as u32 + 1).min(pixels);
    start..end
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;
    use crate::next::testing::{
        color::{BLACK, WHITE},
        extraction::image,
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

    #[rstest]
    #[case::default_compactness(Slic::DEFAULT_COMPACTNESS)]
    #[case::huge_compactness(f64::MAX)]
    fn test_label_every_opaque_pixel(#[case] compactness: f64) {
        // Arrange
        let image = image(&[[Some(BLACK), Some(WHITE), Some(BLACK)]; 3]);
        let slic = Slic {
            compactness,
            ..slic(2)
        };

        // Act
        let actual = slic.label(&image);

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
    fn test_label_pixels_out_of_reach() {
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
    fn test_renumber() {
        // Arrange: center 1 has no pixels.
        let labels = [Some(2), None, Some(0), Some(2)];

        // Act
        let actual = renumber(&labels, 3);

        // Assert
        let expected = [Some(0), None, Some(1), Some(0)].map(|id| id.map(SegmentId::new));
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_cell_size() {
        // Act
        let actual = cell_size(Size::new(5, 3), Size::new(2, 1));

        // Assert
        assert_eq!(actual, Vector([2.5, 3.0]));
    }

    #[test]
    fn test_pixels_in_reach() {
        // Act
        let actual: Vec<usize> =
            pixels_in_reach(Vector([0.0, 0.0]), Vector([1.0, 1.0]), Size::new(3, 3)).collect();

        // Assert
        assert_eq!(actual, vec![0, 1, 3, 4]);
    }

    #[rstest]
    #[case::inside(5.0, 2.0, 10, 3..8)]
    #[case::before_start(1.0, 2.0, 4, 0..4)]
    #[case::after_end(3.0, 2.0, 4, 1..4)]
    #[case::fractional(2.5, 1.5, 10, 1..5)]
    fn test_span(
        #[case] center: f64,
        #[case] reach: f64,
        #[case] pixels: u32,
        #[case] expected: Range<u32>,
    ) {
        // Act
        let actual = span(center, reach, pixels);

        // Assert
        assert_eq!(actual, expected);
    }
}
