use std::{cmp::Ordering, collections::BinaryHeap, num::NonZeroU32};

use crate::next::{
    color::{AlphaColor, Color},
    extraction::{
        centroid::Centroid,
        point::Point,
        segmentation::{SegmentId, compactness, grid::Grid},
    },
    image::{ImageBuf, Position, Size},
    math::DistanceMetric,
};

/// Simple Non-Iterative Clustering, which grows segments from seeds on a grid.
///
/// From "Superpixels and Polygons using Simple Non-Iterative Clustering" (Achanta and
/// Süsstrunk, CVPR 2017).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Snic {
    /// The number of segments to aim for.
    segments: NonZeroU32,
    /// How much distance counts against color difference.
    compactness: f64,
}

impl Snic {
    /// The default for `segments`.
    const DEFAULT_SEGMENTS: NonZeroU32 = NonZeroU32::new(128).unwrap();

    /// The default for `compactness`.
    const DEFAULT_COMPACTNESS: f64 = 0.1;

    /// Creates SNIC with the given options.
    ///
    /// # Arguments
    /// * `segments` - The number of segments to aim for.
    /// * `compactness` - How much distance counts against color difference.
    ///
    /// # Returns
    /// SNIC, or `None` if `compactness` is negative or not finite.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "called by the builder, which is not implemented yet"
        )
    )]
    pub(crate) fn new(segments: NonZeroU32, compactness: f64) -> Option<Self> {
        if !compactness::is_valid(compactness) {
            return None;
        }
        Some(Self {
            segments,
            compactness,
        })
    }

    /// Assigns each pixel of `image` to a segment.
    ///
    /// # Arguments
    /// * `image` - The image to split, with at least one opaque pixel.
    ///
    /// # Returns
    /// The segment of each pixel, row by row, or `None` for a transparent pixel. The numbers run
    /// from 0 without gaps, one for each grid cell with an opaque pixel.
    pub(crate) fn label(&self, image: &ImageBuf<AlphaColor<Color>>) -> Vec<Option<SegmentId>> {
        let size = image.size();
        let grid = Grid::fit(size, self.segments);
        let scale = compactness::scale(self.compactness, size, grid.cell_count());
        let points = Point::of_pixels(image, scale);
        let seeds = grid.find_nearest_to_centers(|index| !points[index].is_weightless());
        let mut labels = grow_segments(&points, size, &seeds);

        // Transparent pixels carry segments across but belong to none.
        for (label, point) in labels.iter_mut().zip(&points) {
            if point.is_weightless() {
                *label = None;
            }
        }
        labels
    }
}

impl Default for Snic {
    fn default() -> Self {
        Self {
            segments: Self::DEFAULT_SEGMENTS,
            compactness: Self::DEFAULT_COMPACTNESS,
        }
    }
}

/// Grows a segment from each seed, adding the closest waiting pixel until none is waiting.
///
/// # Arguments
/// * `points` - The point of each pixel, with colors and positions scaled.
/// * `size` - The size of the image.
/// * `seeds` - The index of the opaque seed of each segment, row by row.
///
/// # Returns
/// The segment of each pixel, row by row, or `None` everywhere if `seeds` is empty.
fn grow_segments(points: &[Point<5>], size: Size, seeds: &[usize]) -> Vec<Option<SegmentId>> {
    let mut labels = vec![None; points.len()];
    let mut centroids = vec![Centroid::default(); seeds.len()];
    let mut queue = BinaryHeap::new();
    for (segment, &index) in (0..).zip(seeds) {
        add_pixel(
            index,
            segment,
            points,
            size,
            &mut queue,
            &mut centroids,
            &mut labels,
        );
    }

    while let Some(Candidate { index, segment, .. }) = queue.pop() {
        let index = index as usize;
        if labels[index].is_some() {
            continue;
        }
        add_pixel(
            index,
            segment,
            points,
            size,
            &mut queue,
            &mut centroids,
            &mut labels,
        );
    }
    labels
}

/// Adds a pixel to a segment, queuing its neighbors that have not joined one.
///
/// # Arguments
/// * `index` - The index of the pixel, row by row.
/// * `segment` - The segment to add the pixel to.
/// * `points` - The point of each pixel, with colors and positions scaled.
/// * `size` - The size of the image.
/// * `queue` - The pixels waiting to join a segment.
/// * `centroids` - The centroid of each segment.
/// * `labels` - The segment of each pixel, or `None` if it has not joined one yet.
fn add_pixel(
    index: usize,
    segment: u32,
    points: &[Point<5>],
    size: Size,
    queue: &mut BinaryHeap<Candidate>,
    centroids: &mut [Centroid<5>],
    labels: &mut [Option<SegmentId>],
) {
    labels[index] = Some(SegmentId::new(segment));
    let centroid = &mut centroids[segment as usize];
    centroid.add(points[index]);
    let center = centroid
        .point()
        .expect("a segment grows from an opaque seed");
    for neighbor in neighbors(index, size) {
        if labels[neighbor].is_some() {
            continue;
        }
        let mut point = points[neighbor];
        // A transparent pixel has no color, so it takes the segment's and only position counts.
        if point.is_weightless() {
            point = point.with_color_of(center);
        }
        let distance = center.distance(point, DistanceMetric::SquaredEuclidean);
        queue.push(Candidate {
            index: neighbor as u32,
            segment,
            distance,
        });
    }
}

/// Returns the pixels above, below, left, and right of a pixel.
///
/// # Arguments
/// * `index` - The index of the pixel, row by row.
/// * `size` - The size of the image.
///
/// # Returns
/// The indices of the neighbors inside the image.
fn neighbors(index: usize, size: Size) -> impl Iterator<Item = usize> {
    let width = size.width as usize;
    let Position { x, y } = size.position_of(index);
    [
        (x > 0).then(|| index - 1),
        (x + 1 < size.width).then(|| index + 1),
        (y > 0).then(|| index - width),
        (y + 1 < size.height).then(|| index + width),
    ]
    .into_iter()
    .flatten()
}

/// A pixel waiting to join a segment, the closest first in a heap.
#[derive(Debug, Clone, Copy)]
struct Candidate {
    /// The index of the pixel, row by row.
    index: u32,
    /// The segment to join.
    segment: u32,
    /// The squared distance to the centroid of the segment.
    distance: f64,
}

impl Ord for Candidate {
    fn cmp(&self, other: &Self) -> Ordering {
        // In priority order, not field order: the closest pixel first, ties to the lowest index.
        // Non-negative floats sort like their bits, which compare faster.
        (other.distance.to_bits(), other.index, other.segment).cmp(&(
            self.distance.to_bits(),
            self.index,
            self.segment,
        ))
    }
}

impl PartialOrd for Candidate {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Candidate {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Candidate {}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use rstest::rstest;

    use super::*;
    use crate::next::testing::{
        color::{BLACK, WHITE, gray},
        extraction::image,
    };

    /// Creates SNIC that aims for `segments` segments.
    fn snic(segments: u32) -> Snic {
        Snic {
            segments: NonZeroU32::new(segments).unwrap(),
            ..Snic::default()
        }
    }

    #[test]
    fn test_new_accepts_valid_compactness() {
        // Act
        let actual = Snic::new(Snic::DEFAULT_SEGMENTS, 0.1);

        // Assert
        assert!(actual.is_some());
    }

    #[test]
    fn test_new_rejects_invalid_compactness() {
        // Act
        let actual = Snic::new(Snic::DEFAULT_SEGMENTS, -0.1);

        // Assert
        assert!(actual.is_none());
    }

    #[test]
    fn test_label_every_opaque_pixel() {
        // Arrange
        let image = image(&[[Some(BLACK), Some(WHITE), Some(BLACK)]; 3]);

        // Act
        let actual = snic(2).label(&image);

        // Assert
        assert!(actual.iter().all(Option::is_some));
    }

    #[test]
    fn test_label_skips_transparent_pixels() {
        // Arrange
        let image = image(&[[Some(BLACK), None]]);

        // Act
        let actual = snic(1).label(&image);

        // Assert
        assert_eq!(actual, [Some(SegmentId::new(0)), None]);
    }

    #[test]
    fn test_label_splits_by_color() {
        // Arrange: black on the left and white on the right.
        let image = image(&[[Some(BLACK), Some(BLACK), Some(WHITE), Some(WHITE)]; 2]);

        // Act
        let actual = snic(2).label(&image);

        // Assert
        let (left, right) = (actual[0], actual[3]);
        assert_ne!(left, right);
        assert_eq!(actual, [left, left, right, right, left, left, right, right]);
    }

    #[test]
    fn test_label_keeps_seeds_without_compactness() {
        // Arrange: one color, so every candidate is as close as a seed. The seeds are pixels 1
        // and 3.
        let image = image(&[[Some(BLACK); 4]]);
        let snic = Snic {
            compactness: 0.0,
            ..snic(2)
        };

        // Act
        let actual = snic.label(&image);

        // Assert
        assert_eq!(
            (actual[1], actual[3]),
            (Some(SegmentId::new(0)), Some(SegmentId::new(1)))
        );
    }

    #[test]
    fn test_label_splits_by_position_with_largest_compactness() {
        // Arrange: one color, so only positions tell the pixels apart.
        let image = image(&[[Some(BLACK); 6]]);
        let snic = Snic {
            compactness: f64::MAX,
            ..snic(2)
        };

        // Act
        let actual = snic.label(&image);

        // Assert
        let (left, right) = (actual[0], actual[5]);
        assert_ne!(left, right);
        assert_eq!(actual, [left, left, left, right, right, right]);
    }

    #[test]
    fn test_label_reaches_pixels_across_transparent_pixels() {
        // Arrange
        let image = image(&[
            [Some(BLACK), None, Some(BLACK)],
            [None, None, None],
            [Some(BLACK), None, Some(BLACK)],
        ]);

        // Act
        let actual = snic(1).label(&image);

        // Assert
        let corner = Some(SegmentId::new(0));
        assert_eq!(
            actual,
            [corner, None, corner, None, None, None, corner, None, corner]
        );
    }

    #[test]
    fn test_label_makes_one_segment_per_cell() {
        // Arrange
        let image = image(&[
            [Some(BLACK), None, Some(BLACK), None],
            [None, Some(BLACK), None, Some(BLACK)],
            [Some(BLACK), None, Some(BLACK), None],
            [None, Some(BLACK), None, Some(BLACK)],
        ]);

        // Act
        let actual = snic(4).label(&image);

        // Assert
        let segments: BTreeSet<usize> = actual.iter().flatten().map(|id| id.index()).collect();
        assert_eq!(segments, BTreeSet::from([0, 1, 2, 3]));
    }

    #[test]
    fn test_label_ignores_colors_of_transparent_pixels() {
        // Arrange
        // Gray is as far from both seeds but closer to white, and transparent pixels hold black.
        let image = image(&[[
            Some(BLACK),
            None,
            None,
            Some(gray(0.6)),
            None,
            None,
            Some(WHITE),
        ]]);

        // Act
        let actual = snic(2).label(&image);

        // Assert
        let (black, white) = (Some(SegmentId::new(0)), Some(SegmentId::new(1)));
        assert_eq!(actual, [black, None, None, white, None, None, white]);
    }

    #[rstest]
    #[case::corner(0, vec![1, 3])]
    #[case::edge(1, vec![0, 2, 4])]
    #[case::center(4, vec![3, 5, 1, 7])]
    #[case::last(8, vec![7, 5])]
    fn test_neighbors(#[case] index: usize, #[case] expected: Vec<usize>) {
        // Act
        let actual: Vec<usize> = neighbors(index, Size::new(3, 3)).collect();

        // Assert
        assert_eq!(actual, expected);
    }

    /// Creates a candidate of a pixel.
    fn candidate(index: u32, segment: u32, distance: f64) -> Candidate {
        Candidate {
            index,
            segment,
            distance,
        }
    }

    #[test]
    fn test_candidates_pop_closest_first() {
        // Arrange
        let mut queue = BinaryHeap::from([candidate(0, 0, 0.2), candidate(1, 0, 0.1)]);

        // Act
        let actual = queue.pop().unwrap();

        // Assert
        assert_eq!(actual, candidate(1, 0, 0.1));
    }

    #[test]
    fn test_candidates_pop_lowest_index_then_segment_on_tie() {
        // Arrange
        let mut queue = BinaryHeap::from([
            candidate(2, 0, 0.1),
            candidate(1, 1, 0.1),
            candidate(1, 0, 0.1),
        ]);

        // Act
        let actual = queue.pop().unwrap();

        // Assert
        assert_eq!(actual, candidate(1, 0, 0.1));
    }
}
