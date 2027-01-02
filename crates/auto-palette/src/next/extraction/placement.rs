use super::{group::SegmentGroup, segmentation::SegmentId, tolerance::ColorTolerance};
use crate::next::{
    color::{AlphaColor, Color},
    image::{ImageBuf, Position, Scaling, Size},
};

/// A method that places each group at the pixel farthest inside the areas of its color.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Placement {
    /// The largest difference between the color of a group and a pixel that looks like it.
    tolerance: ColorTolerance,
}

impl Placement {
    /// Places each group in the original image.
    ///
    /// # Arguments
    /// * `image` - The image that was segmented.
    /// * `scaling` - How the original image was scaled down into `image`.
    /// * `labels` - The segment of each pixel, row by row, or `None` for a pixel in no segment.
    /// * `groups` - The groups of the segments.
    ///
    /// # Returns
    /// The position of each group in the original image, in the same order.
    pub(crate) fn place(
        &self,
        image: &ImageBuf<AlphaColor<Color>>,
        scaling: Scaling,
        labels: &[Option<SegmentId>],
        groups: &[SegmentGroup],
    ) -> Vec<Position> {
        let positions = self.find_positions(image, labels, groups);
        positions
            .into_iter()
            .map(|position| scaling.center_of(position))
            .collect()
    }

    /// Finds the pixel of each group farthest inside the areas of its color.
    ///
    /// # Arguments
    /// * `image` - The image that was segmented.
    /// * `labels` - The segment of each pixel, row by row, or `None` for a pixel in no segment.
    /// * `groups` - The groups of the segments.
    ///
    /// # Returns
    /// The position of each group in `image`, in the same order.
    fn find_positions(
        &self,
        image: &ImageBuf<AlphaColor<Color>>,
        labels: &[Option<SegmentId>],
        groups: &[SegmentGroup],
    ) -> Vec<Position> {
        let size = image.size();
        let mut areas = Areas::new(image, labels, groups);
        areas.remove_other_colors(self.tolerance);
        areas.remove_faint_pixels();
        let depths = measure_depths(size, &areas.group_indices);

        let mut best_candidates: Vec<Option<Candidate>> = vec![None; groups.len()];
        for (index, area) in areas.group_indices.iter().enumerate() {
            let Some(group_index) = *area else {
                continue;
            };

            let group = &groups[group_index];
            let position = size.position_of(index);
            let normalized = position.normalize(size);
            let distance_squared = normalized.distance_squared(group.centroid);
            let candidate = Candidate {
                position,
                depth: depths[index],
                distance_squared,
            };

            let best = &mut best_candidates[group_index];
            if best.is_none_or(|best| candidate.is_better_than(best)) {
                *best = Some(candidate);
            }
        }

        best_candidates
            .into_iter()
            .map(|best| best.expect("a group has a visible pixel").position)
            .collect()
    }
}

/// The areas that the groups cover in the image.
struct Areas<'a> {
    /// The image that was segmented.
    image: &'a ImageBuf<AlphaColor<Color>>,
    /// The groups of the segments.
    groups: &'a [SegmentGroup],
    /// The index of the group of each pixel, or `None` for a pixel in no group.
    group_indices: Vec<Option<usize>>,
}

impl<'a> Areas<'a> {
    /// Creates the areas that the segments of each group cover together.
    ///
    /// # Arguments
    /// * `image` - The image that was segmented.
    /// * `labels` - The segment of each pixel, row by row, or `None` for a pixel in no segment.
    /// * `groups` - The groups of the segments.
    ///
    /// # Returns
    /// The areas of the groups.
    fn new(
        image: &'a ImageBuf<AlphaColor<Color>>,
        labels: &[Option<SegmentId>],
        groups: &'a [SegmentGroup],
    ) -> Self {
        let last_index = labels.iter().flatten().map(|id| id.index()).max();
        let segment_count = last_index.map_or(0, |index| index + 1);
        let mut group_of_segment = vec![None; segment_count];
        for (group_index, group) in groups.iter().enumerate() {
            for id in &group.segments {
                group_of_segment[id.index()] = Some(group_index);
            }
        }

        let group_indices = labels
            .iter()
            .map(|label| label.and_then(|id| group_of_segment[id.index()]))
            .collect();
        Self {
            image,
            groups,
            group_indices,
        }
    }

    /// Removes the pixels that do not look like the color of their group.
    ///
    /// Keeps the closest pixels of a group that has none within the tolerance.
    ///
    /// # Arguments
    /// * `tolerance` - The tolerance within which a pixel looks like the color of its group.
    fn remove_other_colors(&mut self, tolerance: ColorTolerance) {
        let delta_e = tolerance.delta_e();
        let measure_difference = |group_index: usize, pixel: &AlphaColor<Color>| {
            let group = &self.groups[group_index];
            delta_e.difference(group.color, pixel.color())
        };

        let mut closest = vec![f64::INFINITY; self.groups.len()];
        for (area, pixel) in self.group_indices.iter().zip(self.image.pixels()) {
            if let Some(group_index) = *area {
                let difference = measure_difference(group_index, pixel);
                let smallest = &mut closest[group_index];
                *smallest = smallest.min(difference);
            }
        }

        let threshold = tolerance.threshold();
        for (area, pixel) in self.group_indices.iter_mut().zip(self.image.pixels()) {
            *area = area.filter(|&group_index| {
                let max_difference = threshold.max(closest[group_index]);
                measure_difference(group_index, pixel) <= max_difference
            });
        }
    }

    /// Removes the pixels that are much fainter than the mean of their group.
    ///
    /// The mean is weighted by the opacity itself, so neither faint nor few pixels sway it much.
    fn remove_faint_pixels(&mut self) {
        /// The share of the mean opacity that a pixel needs, the default `alphaCutoff` of [glTF].
        ///
        /// [glTF]: https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html#_material_alphacutoff
        const ALPHA_CUTOFF: f64 = 0.5;

        let mut sums = vec![0.0; self.groups.len()];
        let mut weighted_sums = vec![0.0; self.groups.len()];
        for (area, pixel) in self.group_indices.iter().zip(self.image.pixels()) {
            if let Some(group_index) = *area {
                let alpha = pixel.alpha();
                sums[group_index] += alpha;
                weighted_sums[group_index] += alpha * alpha;
            }
        }

        for (area, pixel) in self.group_indices.iter_mut().zip(self.image.pixels()) {
            *area = area.filter(|&group_index| {
                let mean = weighted_sums[group_index] / sums[group_index];
                let min_opacity = ALPHA_CUTOFF * mean;
                pixel.alpha() >= min_opacity
            });
        }
    }
}

/// A pixel that a group could be placed at.
#[derive(Debug, Clone, Copy)]
struct Candidate {
    /// The pixel in the image that was segmented.
    position: Position,
    /// The number of steps from the pixel to the outside of the area.
    depth: u32,
    /// The squared distance to the centroid of the group.
    distance_squared: f64,
}

impl Candidate {
    /// Checks whether the group is better placed here than at another pixel.
    ///
    /// # Arguments
    /// * `other` - The other pixel.
    ///
    /// # Returns
    /// `true` if this pixel is deeper, or as deep and nearer to the centroid.
    fn is_better_than(self, other: Self) -> bool {
        if self.depth == other.depth {
            return self.distance_squared < other.distance_squared;
        }
        self.depth > other.depth
    }
}

/// Measures how far each pixel lies inside its area, in steps that can be diagonal.
///
/// # Arguments
/// * `size` - The size of the image.
/// * `group_indices` - The index of the group of each pixel, or `None` for a pixel in no group.
///
/// # Returns
/// The steps from each pixel to the outside of its area or the image, 0 for a pixel in no group.
fn measure_depths(size: Size, group_indices: &[Option<usize>]) -> Vec<u32> {
    let width = size.width as usize;
    let height = size.height as usize;
    let inner_pixels = (1..height.saturating_sub(1))
        .flat_map(move |y| (1..width.saturating_sub(1)).map(move |x| y * width + x))
        .filter(|&index| group_indices[index].is_some());

    let depth_from = |depths: &[u32], index: usize, neighbors: [usize; 4]| {
        let mut shallowest = u32::MAX;
        for neighbor in neighbors {
            let is_outside = group_indices[neighbor] != group_indices[index];
            let depth = if is_outside { 0 } else { depths[neighbor] };
            shallowest = shallowest.min(depth);
        }
        shallowest + 1
    };

    // The pixels on the border of the image stay one step from the outside.
    let mut depths: Vec<u32> = group_indices
        .iter()
        .map(|area| u32::from(area.is_some()))
        .collect();

    // A chessboard distance transform: from the top left, then back from the bottom right.
    for index in inner_pixels.clone() {
        let above = index - width;
        let neighbors = [above - 1, above, above + 1, index - 1];
        depths[index] = depth_from(&depths, index, neighbors);
    }

    for index in inner_pixels.rev() {
        let below = index + width;
        let neighbors = [below + 1, below, below - 1, index + 1];
        let depth = depth_from(&depths, index, neighbors);
        depths[index] = depths[index].min(depth);
    }
    depths
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;
    use crate::next::{
        image::NormalizedPosition,
        testing::{
            color::{BLACK, WHITE},
            extraction::image,
        },
    };

    /// Creates labels from rows of segment numbers.
    fn labels<const W: usize, const H: usize>(rows: [[u32; W]; H]) -> Vec<Option<SegmentId>> {
        rows.as_flattened()
            .iter()
            .map(|&number| Some(SegmentId::new(number)))
            .collect()
    }

    /// Creates a black group with the centroid at the image center.
    fn black_group(segments: &[u32]) -> SegmentGroup {
        SegmentGroup {
            segments: segments.iter().copied().map(SegmentId::new).collect(),
            color: BLACK,
            centroid: NormalizedPosition::new(0.5, 0.5),
            weight: 1.0,
            saliency: 0.0,
        }
    }

    #[test]
    fn test_place_in_original() {
        // Arrange
        // 3x3 into 1x1 puts the center (1, 1) of the original in the only pixel.
        let image = image(&[[Some(BLACK)]]);
        let scaling = Scaling::new(Size::new(3, 3), image.size());

        // Act
        let actual =
            Placement::default().place(&image, scaling, &labels([[0]]), &[black_group(&[0])]);

        // Assert
        assert_eq!(actual, [Position::new(1, 1)]);
    }

    #[test]
    fn test_find_positions_on_first_pixel_on_tie() {
        // Arrange
        // All four pixels are as deep and as near to the centroid.
        let image = image(&[[Some(BLACK); 2]; 2]);

        // Act
        let actual =
            Placement::default().find_positions(&image, &labels([[0; 2]; 2]), &[black_group(&[0])]);

        // Assert
        assert_eq!(actual, [Position::new(0, 0)]);
    }

    #[test]
    fn test_find_positions_on_pixel_of_color() {
        // Arrange
        // The centroid is as near to the white pixel as to the black one below it.
        let black = Some(BLACK);
        let white = Some(WHITE);
        let image = image(&[[black, white, black], [black, black, black]]);

        // Act
        let actual =
            Placement::default().find_positions(&image, &labels([[0; 3]; 2]), &[black_group(&[0])]);

        // Assert
        assert_eq!(actual, [Position::new(1, 1)]);
    }

    #[test]
    fn test_find_positions_in_faint_image() {
        // Arrange
        let faint = AlphaColor::new(BLACK, 0.1).unwrap();
        let image = ImageBuf::new(Size::new(3, 3), vec![faint; 9]);

        // Act
        let actual =
            Placement::default().find_positions(&image, &labels([[0; 3]; 3]), &[black_group(&[0])]);

        // Assert
        assert_eq!(actual, [Position::new(1, 1)]);
    }

    #[test]
    fn test_find_positions_on_visible_pixel() {
        // Arrange
        // Only column 1 is opaque, and the middle of the faint pixels is farther from the border.
        let faint = AlphaColor::new(BLACK, 0.1).unwrap();
        let visible = AlphaColor::opaque(BLACK);
        let row = [faint, visible, faint, faint, faint];
        let image = ImageBuf::new(Size::new(5, 5), [row; 5].concat());

        // Act
        let actual =
            Placement::default().find_positions(&image, &labels([[0; 5]; 5]), &[black_group(&[0])]);

        // Assert
        assert_eq!(actual, [Position::new(1, 2)]);
    }

    #[test]
    fn test_find_positions_on_faint_pixel_of_color() {
        // Arrange
        let faint = AlphaColor::new(BLACK, 0.1).unwrap();
        let other = AlphaColor::opaque(WHITE);
        let image = ImageBuf::new(Size::new(3, 1), vec![faint, other, other]);

        // Act
        let actual =
            Placement::default().find_positions(&image, &labels([[0; 3]]), &[black_group(&[0])]);

        // Assert
        assert_eq!(actual, [Position::new(0, 0)]);
    }

    #[test]
    fn test_find_positions_away_from_other_colors() {
        // Arrange
        // The centroid is between (2, 1) and (3, 1), which touch the white pixels.
        let black = Some(BLACK);
        let white = Some(WHITE);
        let image = image(&[
            [black, black, black, white, white, white],
            [black, black, black, black, black, black],
            [black, black, black, white, white, white],
        ]);

        // Act
        let actual =
            Placement::default().find_positions(&image, &labels([[0; 6]; 3]), &[black_group(&[0])]);

        // Assert
        assert_eq!(actual, [Position::new(1, 1)]);
    }

    #[test]
    fn test_find_positions_away_from_other_groups() {
        // Arrange
        let image = image(&[[Some(BLACK); 6]; 3]);
        let labels = labels([[0, 0, 0, 1, 1, 1]; 3]);

        // Act
        let actual = Placement::default().find_positions(
            &image,
            &labels,
            &[black_group(&[0]), black_group(&[1])],
        );

        // Assert
        assert_eq!(actual, [Position::new(1, 1), Position::new(4, 1)]);
    }

    #[test]
    fn test_find_positions_across_segments_of_group() {
        // Arrange
        // Each segment alone is deepest one pixel away from the center.
        let image = image(&[[Some(BLACK); 5]; 5]);
        let labels = labels([[0, 0, 0, 1, 1]; 5]);

        // Act
        let actual = Placement::default().find_positions(&image, &labels, &[black_group(&[0, 1])]);

        // Assert
        assert_eq!(actual, [Position::new(2, 2)]);
    }

    #[test]
    fn test_find_positions_in_widest_segment_of_group() {
        // Arrange
        // A black line above a black square.
        let black = Some(BLACK);
        let white = Some(WHITE);
        let image = image(&[
            [black, black, black, black, black],
            [white, white, white, white, white],
            [black, black, black, white, white],
            [black, black, black, white, white],
            [black, black, black, white, white],
        ]);
        let labels = labels([
            [0, 0, 0, 0, 0],
            [1, 1, 1, 1, 1],
            [2, 2, 2, 1, 1],
            [2, 2, 2, 1, 1],
            [2, 2, 2, 1, 1],
        ]);

        // Act
        let actual = Placement::default().find_positions(&image, &labels, &[black_group(&[0, 2])]);

        // Assert
        assert_eq!(actual, [Position::new(1, 3)]);
    }

    #[rstest]
    #[case::one_area(
        [[Some(0); 5]; 5],
        [
            [1, 1, 1, 1, 1],
            [1, 2, 2, 2, 1],
            [1, 2, 3, 2, 1],
            [1, 2, 2, 2, 1],
            [1, 1, 1, 1, 1],
        ]
    )]
    #[case::two_areas(
        [
            [Some(0), Some(0), Some(0), Some(0), Some(0)],
            [Some(0), Some(0), Some(0), Some(0), Some(0)],
            [Some(0), Some(0), Some(0), Some(0), Some(0)],
            [Some(0), Some(0), Some(0), Some(1), Some(1)],
            [Some(0), Some(0), Some(0), Some(1), Some(1)],
        ],
        [
            [1, 1, 1, 1, 1],
            [1, 2, 2, 2, 1],
            [1, 2, 1, 1, 1],
            [1, 2, 1, 1, 1],
            [1, 1, 1, 1, 1],
        ]
    )]
    #[case::pixel_in_no_area(
        [
            [Some(0), Some(0), Some(0), Some(0), Some(0)],
            [Some(0), Some(0), Some(0), Some(0), Some(0)],
            [Some(0), Some(0), None, Some(0), Some(0)],
            [Some(0), Some(0), Some(0), Some(0), Some(0)],
            [Some(0), Some(0), Some(0), Some(0), Some(0)],
        ],
        [
            [1, 1, 1, 1, 1],
            [1, 1, 1, 1, 1],
            [1, 1, 0, 1, 1],
            [1, 1, 1, 1, 1],
            [1, 1, 1, 1, 1],
        ]
    )]
    fn test_measure_depths(
        #[case] group_indices: [[Option<usize>; 5]; 5],
        #[case] expected: [[u32; 5]; 5],
    ) {
        // Act
        let actual = measure_depths(Size::new(5, 5), group_indices.as_flattened());

        // Assert
        assert_eq!(actual, expected.as_flattened());
    }

    #[test]
    fn test_measure_depths_single_row() {
        // Act
        let actual = measure_depths(Size::new(3, 1), &[Some(0); 3]);

        // Assert
        assert_eq!(actual, [1, 1, 1]);
    }
}
