use crate::next::{
    color::{AlphaColor, Color, DeltaE},
    extraction::{
        cell::Cells,
        centroid::Centroid,
        estimation::Estimation,
        point::Point,
        position::Position,
    },
    image::{ImageBuf, Size},
    math::DistanceMetric,
};

/// The number of a segment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SegmentId(u32);

impl SegmentId {
    /// Creates a segment number.
    ///
    /// # Arguments
    /// * `index` - The number.
    ///
    /// # Returns
    /// The segment number.
    #[inline]
    pub(crate) const fn new(index: u32) -> Self {
        Self(index)
    }

    /// Returns the number as an index.
    ///
    /// # Returns
    /// The number, counted from 0.
    #[inline]
    pub(crate) const fn index(self) -> usize {
        self.0 as usize
    }
}

/// The color, center, weight, and radial distance of one segment.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Segment {
    /// The color estimated from the pixels.
    color: Color,
    /// The mean position of the pixels, weighted like `weight`.
    center: Position,
    /// The column and row of the pixel nearest the center among those that look like the color.
    anchor: (u32, u32),
    /// The number of original pixels that the pixels stand for, weighted by their opacity.
    weight: f64,
    /// The mean distance of the pixels from the image center, weighted like `weight`.
    radial_distance: f64,
}

#[cfg(test)]
impl Segment {
    /// Creates a segment from its statistics, with the anchor at the top left pixel.
    ///
    /// # Arguments
    /// * `color` - The color.
    /// * `center` - The center.
    /// * `weight` - The weight.
    /// * `radial_distance` - The mean distance of the pixels from the image center.
    ///
    /// # Returns
    /// The segment with the given statistics.
    pub(crate) const fn new(
        color: Color,
        center: Position,
        weight: f64,
        radial_distance: f64,
    ) -> Self {
        Self {
            color,
            center,
            anchor: (0, 0),
            weight,
            radial_distance,
        }
    }
}

impl Segment {
    /// Collects the statistics of the pixels of one segment.
    ///
    /// # Arguments
    /// * `image` - The image that was segmented.
    /// * `cells` - The cells of original pixels that the pixels of `image` stand for.
    /// * `pixels` - The indices of the pixels of the segment.
    /// * `estimation` - The method that chooses the color from the pixels.
    ///
    /// # Returns
    /// The segment, or `None` if its pixels have no weight.
    fn of_pixels(
        image: &ImageBuf<AlphaColor<Color>>,
        cells: Cells,
        pixels: &[usize],
        estimation: Estimation,
    ) -> Option<Self> {
        let mut centroid = Centroid::default();
        let mut weighted_sum = 0.0;
        let mut colors = Vec::with_capacity(pixels.len());
        for &index in pixels {
            let point = Point::at(image, index).scale_weight(cells.count_pixels(index));
            centroid.add(point);
            weighted_sum += point.weight() * measure_radial_distance(index, image.size());
            colors.push(image.pixels()[index]);
        }
        let mean = centroid.point()?;
        let color = estimation
            .estimate(&colors)
            .expect("a segment with weight has pixels");
        let center = mean.position();
        Some(Self {
            color,
            center,
            anchor: find_anchor(image.size(), pixels, &colors, color, center),
            weight: mean.weight(),
            radial_distance: weighted_sum / mean.weight(),
        })
    }
}

impl Segment {
    /// Returns the color estimated from the pixels.
    ///
    /// # Returns
    /// The color of the segment.
    #[inline]
    pub(crate) const fn color(self) -> Color {
        self.color
    }

    /// Returns the mean position of the pixels, weighted like [`Self::weight`].
    ///
    /// # Returns
    /// The center of the segment.
    #[inline]
    pub(crate) const fn center(self) -> Position {
        self.center
    }

    /// Returns the pixel nearest the center among those that look like the color.
    ///
    /// # Returns
    /// The column and row of the anchor, on a pixel of the color even if the center is not.
    #[inline]
    pub(crate) const fn anchor(self) -> (u32, u32) {
        self.anchor
    }

    /// Returns the number of original pixels that the pixels stand for, weighted by their opacity.
    ///
    /// # Returns
    /// The weight of the segment.
    #[inline]
    pub(crate) const fn weight(self) -> f64 {
        self.weight
    }

    /// Returns the mean distance of the pixels from the image center, weighted like
    /// [`Self::weight`].
    ///
    /// # Returns
    /// The distance, with each axis of the image spanning 0.0 to 1.0.
    #[inline]
    pub(crate) const fn radial_distance(self) -> f64 {
        self.radial_distance
    }
}

/// The segments of an image.
#[derive(Debug, Default)]
pub(crate) struct Segments {
    /// The segments, in the order of their numbers.
    segments: Vec<Segment>,
}

impl Segments {
    /// Collects the color, center, weight, and radial distance of each segment.
    ///
    /// # Arguments
    /// * `image` - The image that was segmented.
    /// * `cells` - The cells of original pixels that the pixels of `image` stand for.
    /// * `labels` - The segment of each pixel of `image`, row by row, or `None` for a pixel in no
    ///   segment. The numbers need not be contiguous.
    /// * `estimation` - The method that chooses the color of each segment from its pixels.
    ///
    /// # Returns
    /// The segments of `image` that have weight.
    ///
    /// # Panics
    /// Panics if the number of `labels` does not match the number of pixels.
    pub(crate) fn of_labels(
        image: &ImageBuf<AlphaColor<Color>>,
        cells: Cells,
        labels: &[Option<SegmentId>],
        estimation: Estimation,
    ) -> Self {
        assert_eq!(
            labels.len(),
            image.pixels().len(),
            "the number of labels does not match the number of pixels"
        );
        let segments = SegmentPixels::of_labels(labels)
            .iter()
            .filter_map(|pixels| Segment::of_pixels(image, cells, pixels, estimation))
            .collect();
        Self { segments }
    }

    /// Returns the segments.
    ///
    /// # Returns
    /// The segments, in the order of their numbers.
    pub(crate) fn segments(&self) -> &[Segment] {
        &self.segments
    }
}

/// The pixels of each segment, in compressed sparse rows.
#[derive(Debug)]
struct SegmentPixels {
    /// Where the pixels of each segment start in `pixels`, with the end appended.
    offsets: Vec<usize>,
    /// The indices of the pixels in a segment, segment by segment and row by row within each.
    pixels: Vec<usize>,
}

impl SegmentPixels {
    /// Groups the pixels by segment.
    ///
    /// # Arguments
    /// * `labels` - The segment of each pixel, row by row, or `None` for a pixel in no segment.
    ///
    /// # Returns
    /// The pixels of each segment, with no pixels for a number no pixel has.
    fn of_labels(labels: &[Option<SegmentId>]) -> Self {
        // Count the pixels of each segment at the index where it will end.
        let mut offsets = vec![0];
        for id in labels.iter().flatten() {
            let end = id.index() + 1;
            if end >= offsets.len() {
                offsets.resize(end + 1, 0);
            }
            offsets[end] += 1;
        }

        // Sum the counts, so that each segment ends where the next one starts.
        for index in 1..offsets.len() {
            offsets[index] += offsets[index - 1];
        }

        // Place each pixel after those of its segment already placed, keeping rows in order.
        let mut next_slots = offsets.clone();
        let mut pixels = vec![0; offsets[offsets.len() - 1]];
        for (index, label) in labels.iter().enumerate() {
            let Some(id) = label else {
                continue;
            };
            pixels[next_slots[id.index()]] = index;
            next_slots[id.index()] += 1;
        }
        Self { offsets, pixels }
    }

    /// Returns the pixels of each segment.
    ///
    /// # Returns
    /// The indices of the pixels of each segment, in the order of their numbers.
    fn iter(&self) -> impl Iterator<Item = &[usize]> {
        self.offsets
            .windows(2)
            .map(|range| &self.pixels[range[0]..range[1]])
    }
}

/// Finds the pixel of a segment nearest its center among those that look like its color.
///
/// # Arguments
/// * `size` - The size of the image that was segmented.
/// * `pixels` - The indices of the pixels of the segment, at least one opaque.
/// * `colors` - The pixels of the segment, in the same order.
/// * `color` - The color of the segment.
/// * `center` - The center of the segment.
///
/// # Returns
/// The column and row of the pixel, the earlier on a tie.
fn find_anchor(
    size: Size,
    pixels: &[usize],
    colors: &[AlphaColor<Color>],
    color: Color,
    center: Position,
) -> (u32, u32) {
    /// How much more a pixel may differ than the closest one, one just noticeable ΔEOK.
    const TOLERANCE: f64 = 0.02;

    let differences: Vec<f64> = colors
        .iter()
        .map(|pixel| {
            if pixel.is_transparent() {
                return f64::INFINITY;
            }
            DeltaE::Ok.measure(color, pixel.color())
        })
        .collect();
    let closest = differences.iter().copied().fold(f64::INFINITY, f64::min);

    let mut anchor = None;
    let mut smallest = f64::INFINITY;
    for (&index, &difference) in pixels.iter().zip(&differences) {
        if difference > closest + TOLERANCE {
            continue;
        }
        let position = Position::of_pixel(index, size);
        let distance = position.distance(center, DistanceMetric::SquaredEuclidean);
        if distance < smallest {
            smallest = distance;
            anchor = Some(index);
        }
    }
    let index = anchor.expect("a segment with weight has an opaque pixel");
    let width = size.width as usize;
    ((index % width) as u32, (index / width) as u32)
}

/// Measures how far a pixel lies from the image center.
///
/// # Arguments
/// * `index` - The index of the pixel, row by row.
/// * `size` - The size of the image, with at least one pixel.
///
/// # Returns
/// The distance, with each axis of the image spanning 0.0 to 1.0.
fn measure_radial_distance(index: usize, size: Size) -> f64 {
    let width = size.width as usize;
    let (column, row) = (index % width, index / width);
    let x = (column as f64 + 0.5) / f64::from(size.width) - 0.5;
    let y = (row as f64 + 0.5) / f64::from(size.height) - 0.5;
    (x * x + y * y).sqrt()
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;
    use crate::{
        assert_approx_eq,
        next::extraction::test_helpers::{self, BLACK, WHITE, gray},
    };

    /// A 2x1 image of an opaque dark pixel and a half-transparent light pixel.
    fn image() -> ImageBuf<AlphaColor<Color>> {
        ImageBuf::new(
            Size::new(2, 1),
            vec![
                AlphaColor::opaque(gray(0.2)),
                AlphaColor::new(gray(0.8), 0.5).unwrap(),
            ],
        )
    }

    /// Collects the segments of an image that was not scaled down, with the default estimation.
    ///
    /// # Arguments
    /// * `image` - The image, the same size as the original.
    /// * `labels` - The segment of each pixel of `image`, row by row.
    ///
    /// # Returns
    /// The segments of `image` that have weight.
    fn of_unscaled(image: &ImageBuf<AlphaColor<Color>>, labels: &[Option<SegmentId>]) -> Segments {
        let cells = Cells::new(image.size(), image.size());
        Segments::of_labels(image, cells, labels, Estimation::default())
    }

    #[test]
    fn test_index() {
        // Act
        let actual = SegmentId::new(3).index();

        // Assert
        assert_eq!(actual, 3);
    }

    #[test]
    fn test_of_labels_counts_segments() {
        // Act
        let actual = of_unscaled(
            &image(),
            &[Some(SegmentId::new(0)), Some(SegmentId::new(1))],
        );

        // Assert
        assert_eq!(actual.segments.len(), 2);
    }

    #[test]
    fn test_of_labels_drops_unused_numbers() {
        // Act
        let actual = of_unscaled(
            &image(),
            &[Some(SegmentId::new(3)), Some(SegmentId::new(1))],
        );

        // Assert
        assert_eq!(actual.segments.len(), 2);
    }

    #[test]
    fn test_of_labels_orders_segments_by_number() {
        // Act
        let actual = of_unscaled(
            &image(),
            &[Some(SegmentId::new(3)), Some(SegmentId::new(1))],
        );

        // Assert: number 1 is the half-transparent pixel.
        assert_approx_eq!(actual.segments[0].weight(), 0.5);
    }

    #[test]
    fn test_of_labels_sums_opacity_as_weight() {
        // Act: both pixels in one segment.
        let actual = of_unscaled(&image(), &[Some(SegmentId::new(0)); 2]);

        // Assert
        assert_approx_eq!(actual.segments[0].weight(), 1.5);
    }

    #[test]
    fn test_of_labels_counts_original_pixels_as_weight() {
        // Arrange: 3x1 into 2x1 puts the original pixels 0 and 1 in the first pixel.
        let image = image();
        let cells = Cells::new(Size::new(3, 1), image.size());
        let labels = [Some(SegmentId::new(0)), Some(SegmentId::new(1))];

        // Act
        let actual = Segments::of_labels(&image, cells, &labels, Estimation::default());

        // Assert: 2 opaque pixels and 1 half-transparent pixel.
        assert_approx_eq!(actual.segments[0].weight(), 2.0);
        assert_approx_eq!(actual.segments[1].weight(), 0.5);
    }

    #[test]
    fn test_of_labels_estimates_color_from_pixels() {
        // Arrange
        let image = image();

        // Act: both pixels in one segment.
        let actual = of_unscaled(&image, &[Some(SegmentId::new(0)); 2]);

        // Assert
        let color = actual.segments[0].color().to_oklab();
        let estimate = Estimation::default().estimate(image.pixels()).unwrap();
        let expected = estimate.to_oklab();
        assert_eq!(
            [color.l, color.a, color.b],
            [expected.l, expected.a, expected.b]
        );
    }

    #[test]
    fn test_of_labels_weights_center_by_opacity() {
        // Act: both pixels in one segment.
        let actual = of_unscaled(&image(), &[Some(SegmentId::new(0)); 2]);

        // Assert: (0.25 * 1.0 + 0.75 * 0.5) / 1.5
        assert_approx_eq!(actual.segments[0].center().x, 0.625 / 1.5);
    }

    #[test]
    fn test_of_labels_anchors_segment_on_pixel_of_its_color() {
        // Arrange: the white pixel above the center is as near as the black pixel below it.
        let image = test_helpers::image(&[
            [Some(BLACK), Some(WHITE), Some(BLACK)],
            [Some(BLACK), Some(BLACK), Some(BLACK)],
        ]);

        // Act
        let actual = of_unscaled(&image, &[Some(SegmentId::new(0)); 6]);

        // Assert
        assert_eq!(actual.segments[0].anchor(), (1, 1));
    }

    #[test]
    fn test_of_labels_anchors_segment_on_its_opaque_pixel() {
        // Arrange: the center of the two opaque pixels is the transparent pixel between them.
        let image = test_helpers::image(&[[Some(BLACK), None, Some(BLACK)]]);

        // Act
        let actual = of_unscaled(&image, &[Some(SegmentId::new(0)); 3]);

        // Assert
        assert_eq!(actual.segments[0].anchor(), (0, 0));
    }

    #[test]
    fn test_of_labels_averages_radial_distance_over_pixels() {
        // Arrange
        let image = test_helpers::image(&[[Some(BLACK); 4]]);
        let labels = [Some(SegmentId::new(0)), None, None, Some(SegmentId::new(0))];

        // Act
        let actual = of_unscaled(&image, &labels);

        // Assert
        assert_approx_eq!(actual.segments[0].radial_distance(), 0.375);
    }

    #[test]
    fn test_of_labels_weights_radial_distance_by_opacity() {
        // Arrange
        let image = ImageBuf::new(
            Size::new(3, 1),
            vec![
                AlphaColor::opaque(BLACK),
                AlphaColor::new(BLACK, 0.5).unwrap(),
                AlphaColor::opaque(BLACK),
            ],
        );
        let labels = [Some(SegmentId::new(0)), Some(SegmentId::new(0)), None];

        // Act
        let actual = of_unscaled(&image, &labels);

        // Assert: (1/3 * 1.0 + 0 * 0.5) / 1.5
        assert_approx_eq!(actual.segments[0].radial_distance(), 2.0 / 9.0);
    }

    #[test]
    fn test_of_labels_drops_weightless_segments() {
        // Arrange
        let image = test_helpers::image(&[[Some(BLACK), None]]);
        let labels = [Some(SegmentId::new(0)), Some(SegmentId::new(1))];

        // Act
        let actual = of_unscaled(&image, &labels);

        // Assert
        assert_eq!(actual.segments.len(), 1);
    }

    #[test]
    fn test_of_labels_skips_unlabeled_pixels() {
        // Act
        let actual = of_unscaled(&image(), &[Some(SegmentId::new(0)), None]);

        // Assert
        assert_eq!(actual.segments[0].weight(), 1.0);
    }

    #[test]
    fn test_of_labels_without_labels() {
        // Act
        let actual = of_unscaled(&image(), &[None; 2]);

        // Assert
        assert!(actual.segments.is_empty());
    }

    #[test]
    #[should_panic(expected = "the number of labels does not match the number of pixels")]
    fn test_of_labels_label_count_mismatch() {
        // Act
        let _ = of_unscaled(&image(), &[None]);
    }

    #[test]
    fn test_segment_pixels_of_labels() {
        // Arrange
        let labels = [
            Some(SegmentId::new(1)),
            Some(SegmentId::new(0)),
            None,
            Some(SegmentId::new(1)),
        ];

        // Act
        let actual = SegmentPixels::of_labels(&labels);

        // Assert
        assert_eq!(actual.iter().collect::<Vec<_>>(), [&[1][..], &[0, 3]]);
    }

    #[rstest]
    #[case::corner(0, 0.450_694)]
    #[case::inner(5, 0.279_508)]
    fn test_measure_radial_distance(#[case] index: usize, #[case] expected: f64) {
        // Act
        let actual = measure_radial_distance(index, Size::new(4, 2));

        // Assert
        assert_approx_eq!(actual, expected);
    }
}
