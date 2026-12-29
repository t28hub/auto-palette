use std::{
    collections::{BinaryHeap, VecDeque},
    num::NonZeroU32,
};

use crate::next::{
    color::{AlphaColor, Color, DeltaE},
    extraction::{
        centroid::Centroid,
        point::Point,
        segmentation::{SegmentId, candidate::Candidate},
    },
    image::{ImageBuf, Position, Size},
    math::DistanceMetric,
};

/// Density-Based Spatial Clustering of Applications with Noise, on the grid of pixels.
///
/// The density is from
/// "Color Image Segmentation Using Density-Based Clustering" (Ye et al., ICASSP 2003).
///
/// The largest size of a segment is from
/// "Real-Time Superpixel Segmentation by DBSCAN Clustering Algorithm" (Shen et al., TIP 2016).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Dbscan {
    /// The number of segments to aim for.
    segments: NonZeroU32,
    /// The largest ΔEOK between similar colors.
    epsilon: f64,
}

impl Dbscan {
    /// The default for `segments`.
    const DEFAULT_SEGMENTS: NonZeroU32 = NonZeroU32::new(128).unwrap();

    /// The JND of [CSS Color 4](https://www.w3.org/TR/css-color-4/#binsearch).
    const DEFAULT_EPSILON: f64 = 0.02;

    /// Assigns each pixel of `image` to a segment.
    ///
    /// # Arguments
    /// * `image` - The image to split, with at least one opaque pixel.
    ///
    /// # Returns
    /// The segment of each pixel, row by row, or `None` for a transparent pixel.
    pub(crate) fn label(&self, image: &ImageBuf<AlphaColor<Color>>) -> Vec<Option<SegmentId>> {
        let points: Vec<Point<3>> = image
            .pixels()
            .iter()
            .map(|pixel| Point::of_vector(DeltaE::Ok.embed(pixel.color()), pixel.alpha()))
            .collect();
        let opaque_count = points.iter().filter(|point| !point.is_weightless()).count();
        let capacity = opaque_count.div_ceil(self.segments.get() as usize);
        let mut partition = Partition::new(&points, image.size(), capacity);

        // Merge adjacent pixels of similar colors.
        let threshold = self.epsilon * self.epsilon;
        partition.add_segments(|point: Point<3>, other: Point<3>| {
            let distance = point.distance(other, DistanceMetric::SquaredEuclidean);
            distance <= threshold
        });

        // Merge the rest by position, so that no segment takes in a whole noisy area.
        partition.add_segments(|_: Point<3>, _: Point<3>| true);
        partition.join_closest();

        // Transparent pixels cut off the pixels still left, so only color groups them.
        partition.group_by_color();
        partition.labels
    }
}

impl Default for Dbscan {
    fn default() -> Self {
        Self {
            segments: Self::DEFAULT_SEGMENTS,
            epsilon: Self::DEFAULT_EPSILON,
        }
    }
}

/// How a pixel can take part in a new segment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PixelState {
    /// It can join a segment and extend it.
    Core,
    /// It can join a segment, but not extend it.
    NonCore,
    /// It cannot join a segment.
    Unavailable,
}

/// The pixels of an image, split into segments step by step.
struct Partition<'a> {
    /// The color of each pixel.
    points: &'a [Point<3>],
    /// The size of the image.
    size: Size,
    /// The largest number of pixels in a segment.
    capacity: usize,
    /// The mean color of each segment.
    centers: Vec<Point<3>>,
    /// The segment of each pixel, or `None` if it is in no segment.
    labels: Vec<Option<SegmentId>>,
}

impl<'a> Partition<'a> {
    /// Creates a partition with no segments.
    ///
    /// # Arguments
    /// * `points` - The color of each pixel.
    /// * `size` - The size of the image.
    /// * `capacity` - The largest number of pixels in a segment.
    ///
    /// # Returns
    /// The partition.
    fn new(points: &'a [Point<3>], size: Size, capacity: usize) -> Self {
        Self {
            points,
            size,
            capacity,
            centers: Vec::new(),
            labels: vec![None; points.len()],
        }
    }

    /// Adds a segment for each dense area of the pixels in no segment.
    ///
    /// # Arguments
    /// * `is_mergeable` - Whether two adjacent pixels can be in the same segment.
    fn add_segments(&mut self, is_mergeable: impl Fn(Point<3>, Point<3>) -> bool) {
        // A quarter, like the default of `enforceLabelConnectivity` in OpenCV.
        let smallest = self.capacity.div_ceil(4);
        let mut states: Vec<PixelState> = (0..self.points.len())
            .map(|index| self.classify(index, &is_mergeable))
            .collect();

        for seed in 0..self.points.len() {
            if states[seed] != PixelState::Core {
                continue;
            }

            let members = self.grow_segment(seed, &is_mergeable, &mut states);
            if members.len() >= smallest {
                self.add_segment(&members);
            }
        }
    }

    /// Classifies a pixel by how many of the opaque pixels around it are mergeable with it.
    ///
    /// # Arguments
    /// * `index` - The index of the pixel, row by row.
    /// * `is_mergeable` - Whether two adjacent pixels can be in the same segment.
    ///
    /// # Returns
    /// The state, a core pixel if at least half are mergeable.
    fn classify(
        &self,
        index: usize,
        is_mergeable: &impl Fn(Point<3>, Point<3>) -> bool,
    ) -> PixelState {
        if self.points[index].is_weightless() || self.labels[index].is_some() {
            return PixelState::Unavailable;
        }

        let mut opaque_count = 0;
        let mut mergeable_count = 0;
        window(index, self.size).for_each(|neighbor| {
            if self.points[neighbor].is_weightless() {
                return;
            }

            opaque_count += 1;
            let is_free = self.labels[neighbor].is_none();
            if is_free && is_mergeable(self.points[index], self.points[neighbor]) {
                mergeable_count += 1;
            }
        });

        if 2 * mergeable_count >= opaque_count {
            PixelState::Core
        } else {
            PixelState::NonCore
        }
    }

    /// Grows a segment from a core pixel until it is full or no mergeable pixel is adjacent.
    ///
    /// # Arguments
    /// * `seed` - The index of the core pixel to start from.
    /// * `is_mergeable` - Whether two adjacent pixels can be in the same segment.
    /// * `states` - The state of each pixel, set to unavailable for the members.
    ///
    /// # Returns
    /// The indices of the pixels in the segment, in the order they joined.
    fn grow_segment(
        &self,
        seed: usize,
        is_mergeable: &impl Fn(Point<3>, Point<3>) -> bool,
        states: &mut [PixelState],
    ) -> Vec<usize> {
        let mut members = vec![seed];
        let mut cores = VecDeque::from([seed]);
        states[seed] = PixelState::Unavailable;
        while let Some(index) = cores.pop_front() {
            window(index, self.size).for_each(|neighbor| {
                if members.len() >= self.capacity {
                    return;
                }

                let state = states[neighbor];
                if state == PixelState::Unavailable {
                    return;
                }

                if !is_mergeable(self.points[index], self.points[neighbor]) {
                    return;
                }

                if state == PixelState::Core {
                    cores.push_back(neighbor);
                }
                states[neighbor] = PixelState::Unavailable;
                members.push(neighbor);
            });
        }
        members
    }

    /// Adds a segment.
    ///
    /// # Arguments
    /// * `members` - The indices of the pixels in the segment, all opaque and in no segment.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "there are at most as many segments as pixels, which fit in `u32`"
    )]
    fn add_segment(&mut self, members: &[usize]) {
        let id = SegmentId::new(self.centers.len() as u32);
        let mut centroid = Centroid::default();
        for &member in members {
            self.labels[member] = Some(id);
            centroid.add(self.points[member]);
        }
        let center = centroid.point().expect("a segment has only opaque pixels");
        self.centers.push(center);
    }

    /// Joins the pixels in no segment to the adjacent segment with the closest color.
    fn join_closest(&mut self) {
        let mut queue = BinaryHeap::new();
        for index in 0..self.labels.len() {
            if let Some(id) = self.labels[index] {
                self.queue_neighbors(index, id, &mut queue);
            }
        }

        while let Some(Candidate { index, segment, .. }) = queue.pop() {
            let index = index as usize;
            if self.labels[index].is_some() {
                continue;
            }

            self.labels[index] = Some(segment);
            self.queue_neighbors(index, segment, &mut queue);
        }
    }

    /// Queues the opaque pixels around a pixel that are in no segment.
    ///
    /// # Arguments
    /// * `index` - The index of the pixel, row by row.
    /// * `id` - The segment of the pixel.
    /// * `queue` - The pixels waiting to join a segment.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the number of pixels fits in `u32`"
    )]
    fn queue_neighbors(&self, index: usize, id: SegmentId, queue: &mut BinaryHeap<Candidate>) {
        let center = self.centers[id.index()];
        window(index, self.size).for_each(|neighbor| {
            let point = self.points[neighbor];
            if self.labels[neighbor].is_some() || point.is_weightless() {
                return;
            }
            queue.push(Candidate {
                index: neighbor as u32,
                segment: id,
                distance: center.distance(point, DistanceMetric::SquaredEuclidean),
            });
        });
    }

    /// Groups the opaque pixels in no segment into segments of similar colors, wherever they are.
    fn group_by_color(&mut self) {
        let mut rest: Vec<usize> = (0..self.points.len())
            .filter(|&index| self.labels[index].is_none() && !self.points[index].is_weightless())
            .collect();
        // The bits of a color put equal colors side by side, ordered by lightness.
        rest.sort_by_key(|&index| self.points[index].vector().0.map(f64::to_bits));
        for members in rest.chunks(self.capacity) {
            self.add_segment(members);
        }
    }
}

/// Returns the pixels in the 3x3 window around a pixel, with the pixel itself.
///
/// # Arguments
/// * `index` - The index of the pixel, row by row.
/// * `size` - The size of the image.
///
/// # Returns
/// The indices of the pixels inside the image, row by row.
fn window(index: usize, size: Size) -> impl Iterator<Item = usize> {
    let width = size.width as usize;
    let Position { x, y } = size.position_of(index);
    let columns = x.saturating_sub(1)..x.saturating_add(2).min(size.width);
    let rows = y.saturating_sub(1)..y.saturating_add(2).min(size.height);
    // `for_each` on the result runs faster than `for`.
    rows.flat_map(move |y| {
        let row_start = y as usize * width;
        columns.clone().map(move |x| row_start + x as usize)
    })
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;
    use crate::next::testing::{
        color::{BLACK, WHITE, gray},
        extraction::image,
    };

    /// Creates DBSCAN that aims for `segments` segments.
    fn dbscan(segments: u32) -> Dbscan {
        Dbscan {
            segments: NonZeroU32::new(segments).unwrap(),
            ..Dbscan::default()
        }
    }

    /// Creates labels from segment numbers.
    fn labels<const N: usize>(numbers: [Option<u32>; N]) -> [Option<SegmentId>; N] {
        numbers.map(|number| number.map(SegmentId::new))
    }

    #[test]
    fn test_label_skips_transparent_pixels() {
        // Arrange
        let image = image(&[[Some(BLACK), None]]);

        // Act
        let actual = dbscan(1).label(&image);

        // Assert
        assert_eq!(actual, labels([Some(0), None]));
    }

    #[rstest]
    #[case::similar(0.51, [Some(0), Some(0), Some(0), Some(0)])]
    #[case::different(0.53, [Some(0), Some(0), Some(1), Some(1)])]
    fn test_label_splits_by_color(#[case] lightness: f64, #[case] expected: [Option<u32>; 4]) {
        // Arrange
        let left = Some(gray(0.5));
        let right = Some(gray(lightness));
        let image = image(&[[left, left, right, right]]);

        // Act
        let actual = dbscan(1).label(&image);

        // Assert
        assert_eq!(actual, labels(expected));
    }

    #[test]
    fn test_label_splits_large_area() {
        // Arrange
        let image = image(&[[Some(BLACK); 2]; 3]);

        // Act
        let actual = dbscan(3).label(&image);

        // Assert
        assert_eq!(
            actual,
            labels([Some(0), Some(0), Some(1), Some(1), Some(2), Some(2)])
        );
    }

    #[test]
    fn test_label_joins_small_area_to_closest_color() {
        // Arrange
        // Gray is closer to white, and too small for a segment.
        let image = image(&[[
            Some(BLACK),
            Some(BLACK),
            Some(gray(0.6)),
            Some(WHITE),
            Some(WHITE),
        ]]);

        // Act
        let actual = dbscan(1).label(&image);

        // Assert
        assert_eq!(
            actual,
            labels([Some(0), Some(0), Some(1), Some(1), Some(1)])
        );
    }

    #[test]
    fn test_label_groups_noise_by_position() {
        // Arrange
        // No pixel has the color of a neighbor.
        let image = image(&[[
            Some(BLACK),
            Some(WHITE),
            Some(BLACK),
            Some(WHITE),
            Some(BLACK),
            Some(WHITE),
            Some(BLACK),
            Some(WHITE),
            Some(BLACK),
            Some(WHITE),
        ]]);

        // Act
        let actual = dbscan(2).label(&image);

        // Assert
        let left = Some(0);
        let right = Some(1);
        assert_eq!(
            actual,
            labels([
                left, left, left, left, left, right, right, right, right, right
            ])
        );
    }

    #[test]
    fn test_label_keeps_small_area_across_transparent_pixels() {
        // Arrange
        let image = image(&[[
            Some(BLACK),
            Some(BLACK),
            Some(BLACK),
            Some(BLACK),
            None,
            Some(WHITE),
        ]]);

        // Act
        let actual = dbscan(1).label(&image);

        // Assert
        assert_eq!(
            actual,
            labels([Some(0), Some(0), Some(0), Some(0), None, Some(1)])
        );
    }

    #[test]
    fn test_label_groups_scattered_pixels_by_color() {
        // Arrange
        // Five black and five white pixels, each too small for a segment.
        let black = Some(BLACK);
        let white = Some(WHITE);
        let image = image(&[[
            black, None, white, None, black, None, white, None, black, None, white, None, black,
            None, white, None, black, None, white,
        ]]);

        // Act
        let actual = dbscan(2).label(&image);

        // Assert
        let black = Some(0);
        let white = Some(1);
        assert_eq!(
            actual,
            labels([
                black, None, white, None, black, None, white, None, black, None, white, None,
                black, None, white, None, black, None, white,
            ])
        );
    }

    #[rstest]
    #[case::half([WHITE, BLACK, BLACK, WHITE], [1.0, 1.0, 1.0, 1.0], PixelState::Core)]
    #[case::third([WHITE, BLACK, WHITE, WHITE], [1.0, 1.0, 1.0, 0.0], PixelState::NonCore)]
    #[case::half_of_opaque([WHITE, BLACK, WHITE, WHITE], [1.0, 1.0, 0.0, 0.0], PixelState::Core)]
    #[case::transparent([WHITE, WHITE, WHITE, WHITE], [1.0, 0.0, 1.0, 1.0], PixelState::Unavailable)]
    fn test_classify(
        #[case] colors: [Color; 4],
        #[case] weights: [f64; 4],
        #[case] expected: PixelState,
    ) {
        // Arrange
        let points: Vec<Point<3>> = colors
            .iter()
            .zip(weights)
            .map(|(&color, weight)| Point::of_vector(DeltaE::Ok.embed(color), weight))
            .collect();
        let partition = Partition::new(&points, Size::new(2, 2), 4);
        let is_mergeable = |point: Point<3>, other: Point<3>| point.vector() == other.vector();

        // Act
        let actual = partition.classify(1, &is_mergeable);

        // Assert
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case::corner(0, vec![0, 1, 3, 4])]
    #[case::edge(1, vec![0, 1, 2, 3, 4, 5])]
    #[case::center(4, vec![0, 1, 2, 3, 4, 5, 6, 7, 8])]
    #[case::last(8, vec![4, 5, 7, 8])]
    fn test_window(#[case] index: usize, #[case] expected: Vec<usize>) {
        // Act
        let actual: Vec<usize> = window(index, Size::new(3, 3)).collect();

        // Assert
        assert_eq!(actual, expected);
    }
}
