use super::{centroid::Centroid, estimation::Estimation, point::Point, segmentation::SegmentId};
use crate::next::{
    color::{AlphaColor, Color, DeltaE},
    image::{ImageBuf, NormalizedPosition, Position, Scaling, Size},
    math::DistanceMetric,
};

/// The color, centroid, weight, and radial distance of one segment.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Segment {
    /// The color estimated from the pixels.
    color: Color,
    /// The mean position of the pixels, weighted like `weight`.
    centroid: NormalizedPosition,
    /// A pixel of the color near the centroid, in the original image.
    position: Position,
    /// The number of original pixels that the pixels stand for, weighted by their opacity.
    weight: f64,
    /// The mean distance of the pixels from the image center, weighted like `weight`.
    radial_distance: f64,
}

#[cfg(test)]
impl Segment {
    /// Creates a segment from its statistics, with the position at the top left pixel.
    ///
    /// # Arguments
    /// * `color` - The color.
    /// * `centroid` - The centroid.
    /// * `weight` - The weight.
    /// * `radial_distance` - The mean distance of the pixels from the image center.
    ///
    /// # Returns
    /// The segment with the given statistics.
    pub(crate) const fn new(
        color: Color,
        centroid: NormalizedPosition,
        weight: f64,
        radial_distance: f64,
    ) -> Self {
        Self {
            color,
            centroid,
            position: Position::new(0, 0),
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
    /// * `scaling` - How the original image was scaled down into `image`.
    /// * `pixels` - The indices of the pixels of the segment.
    /// * `estimation` - The method that chooses the color from the pixels.
    ///
    /// # Returns
    /// The segment, or `None` if its pixels have no weight.
    fn of_pixels(
        image: &ImageBuf<AlphaColor<Color>>,
        scaling: Scaling,
        pixels: &[usize],
        estimation: Estimation,
    ) -> Option<Self> {
        // Count each pixel by its opacity times the original pixels of its cell.
        let mut centroid = Centroid::default();
        let mut weighted_distance = 0.0;
        let mut colors = Vec::with_capacity(pixels.len());
        for &index in pixels {
            let pixel = image.pixels()[index];
            let position = image.size().position_of(index);
            let normalized = position.normalize(image.size());
            let weight = pixel.alpha() * scaling.pixel_count_of(position) as f64;
            let point = Point::new(pixel.color(), normalized, weight);
            centroid.add(point);
            weighted_distance += point.weight() * radial_distance(position, image.size());
            colors.push(pixel);
        }

        // Only transparent pixels leave no weight, and no mean to take.
        let mean = centroid.point()?;
        let weight = mean.weight();

        let color = estimation
            .estimate(&colors)
            .expect("a segment with weight has pixels");
        let centroid = mean.normalized_position();
        let nearest = find_position(image.size(), pixels, &colors, color, centroid);
        let position = scaling.center_of(nearest);
        Some(Self {
            color,
            centroid,
            position,
            weight,
            radial_distance: weighted_distance / weight,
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
    /// The centroid of the segment.
    #[inline]
    pub(crate) const fn centroid(self) -> NormalizedPosition {
        self.centroid
    }

    /// Returns the pixel nearest the centroid among those that look like the color.
    ///
    /// # Returns
    /// A pixel of the color near the centroid, in the original image.
    #[inline]
    pub(crate) const fn position(self) -> Position {
        self.position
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

/// Summarizes the color, centroid, weight, and radial distance of each segment.
///
/// # Arguments
/// * `image` - The image that was segmented.
/// * `scaling` - How the original image was scaled down into `image`.
/// * `labels` - The segment of each pixel of `image`, row by row, or `None` for a pixel in no
///   segment. The numbers need not be contiguous.
/// * `estimation` - The method that chooses the color of each segment from its pixels.
///
/// # Returns
/// The segments of `image` that have weight, in the order of their numbers.
///
/// # Panics
/// Panics if the number of `labels` does not match the number of pixels.
pub(crate) fn summarize_segments(
    image: &ImageBuf<AlphaColor<Color>>,
    scaling: Scaling,
    labels: &[Option<SegmentId>],
    estimation: Estimation,
) -> Vec<Segment> {
    assert_eq!(
        labels.len(),
        image.pixels().len(),
        "the number of labels does not match the number of pixels"
    );

    let segment_pixels = SegmentPixels::of_labels(labels);
    segment_pixels
        .iter()
        .filter_map(|pixels| Segment::of_pixels(image, scaling, pixels, estimation))
        .collect()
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

/// Finds the pixel of a segment nearest its centroid among those that look like its color.
///
/// # Arguments
/// * `size` - The size of the image that was segmented.
/// * `pixels` - The indices of the pixels of the segment, at least one opaque.
/// * `colors` - The pixels of the segment, in the same order.
/// * `color` - The color of the segment.
/// * `centroid` - The centroid of the segment.
///
/// # Returns
/// The pixel in the image that was segmented, the earlier on a tie.
fn find_position(
    size: Size,
    pixels: &[usize],
    colors: &[AlphaColor<Color>],
    color: Color,
    centroid: NormalizedPosition,
) -> Position {
    /// How much more a pixel may differ than the closest one, one just noticeable ΔEOK.
    const TOLERANCE: f64 = 0.02;

    // Transparent pixels never look like the color.
    let differences: Vec<f64> = colors
        .iter()
        .map(|pixel| {
            if pixel.is_transparent() {
                return f64::INFINITY;
            }
            DeltaE::Ok.difference(color, pixel.color())
        })
        .collect();
    let closest = differences.iter().copied().fold(f64::INFINITY, f64::min);

    // Among the pixels that look like the color, take the one nearest the centroid.
    let mut nearest = None;
    let mut smallest = f64::INFINITY;
    for (&index, &difference) in pixels.iter().zip(&differences) {
        if difference > closest + TOLERANCE {
            continue;
        }
        let position = size.position_of(index);
        let normalized = position.normalize(size);
        let distance = normalized.distance(centroid, DistanceMetric::SquaredEuclidean);
        if distance < smallest {
            smallest = distance;
            nearest = Some(position);
        }
    }
    nearest.expect("a segment with weight has an opaque pixel")
}

/// Measures how far a pixel lies from the image center.
///
/// # Arguments
/// * `position` - The pixel in the image.
/// * `size` - The size of the image, with at least one pixel.
///
/// # Returns
/// The distance, with each axis of the image spanning 0.0 to 1.0.
fn radial_distance(position: Position, size: Size) -> f64 {
    let offset_x = (f64::from(position.x) + 0.5) / f64::from(size.width) - 0.5;
    let offset_y = (f64::from(position.y) + 0.5) / f64::from(size.height) - 0.5;
    (offset_x * offset_x + offset_y * offset_y).sqrt()
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;
    use crate::{
        assert_approx_eq,
        next::testing::{
            color::{BLACK, WHITE, gray},
            extraction::image,
        },
    };

    /// A 2x1 image of an opaque dark pixel and a half-transparent light pixel.
    fn image_with_half_transparent_pixel() -> ImageBuf<AlphaColor<Color>> {
        ImageBuf::new(
            Size::new(2, 1),
            vec![
                AlphaColor::opaque(gray(0.2)),
                AlphaColor::new(gray(0.8), 0.5).unwrap(),
            ],
        )
    }

    /// Summarizes the segments of an image that was not scaled down, with the default estimation.
    ///
    /// # Arguments
    /// * `image` - The image, the same size as the original.
    /// * `labels` - The segment of each pixel of `image`, row by row.
    ///
    /// # Returns
    /// The segments of `image` that have weight.
    fn summarize_unscaled(
        image: &ImageBuf<AlphaColor<Color>>,
        labels: &[Option<SegmentId>],
    ) -> Vec<Segment> {
        let scaling = Scaling::new(image.size(), image.size());
        summarize_segments(image, scaling, labels, Estimation::default())
    }

    #[test]
    fn test_summarize_segments_counts_segments() {
        // Act
        let actual = summarize_unscaled(
            &image_with_half_transparent_pixel(),
            &[Some(SegmentId::new(0)), Some(SegmentId::new(1))],
        );

        // Assert
        assert_eq!(actual.len(), 2);
    }

    #[test]
    fn test_summarize_segments_drops_unused_numbers() {
        // Act
        let actual = summarize_unscaled(
            &image_with_half_transparent_pixel(),
            &[Some(SegmentId::new(3)), Some(SegmentId::new(1))],
        );

        // Assert
        assert_eq!(actual.len(), 2);
    }

    #[test]
    fn test_summarize_segments_orders_segments_by_number() {
        // Act
        let actual = summarize_unscaled(
            &image_with_half_transparent_pixel(),
            &[Some(SegmentId::new(3)), Some(SegmentId::new(1))],
        );

        // Assert: number 1 is the half-transparent pixel.
        assert_approx_eq!(actual[0].weight(), 0.5);
    }

    #[test]
    fn test_summarize_segments_sums_opacity_as_weight() {
        // Act: both pixels in one segment.
        let actual = summarize_unscaled(
            &image_with_half_transparent_pixel(),
            &[Some(SegmentId::new(0)); 2],
        );

        // Assert
        assert_approx_eq!(actual[0].weight(), 1.5);
    }

    #[test]
    fn test_summarize_segments_counts_original_pixels_as_weight() {
        // Arrange: 3x1 into 2x1 puts the original pixels 0 and 1 in the first pixel.
        let image = image_with_half_transparent_pixel();
        let scaling = Scaling::new(Size::new(3, 1), image.size());
        let labels = [Some(SegmentId::new(0)), Some(SegmentId::new(1))];

        // Act
        let actual = summarize_segments(&image, scaling, &labels, Estimation::default());

        // Assert: 2 opaque pixels and 1 half-transparent pixel.
        assert_approx_eq!(actual[0].weight(), 2.0);
        assert_approx_eq!(actual[1].weight(), 0.5);
    }

    #[test]
    fn test_summarize_segments_places_position_in_original() {
        // Arrange: 3x1 into 2x1 puts the original pixel 2 in the second pixel.
        let image = image_with_half_transparent_pixel();
        let scaling = Scaling::new(Size::new(3, 1), image.size());
        let labels = [Some(SegmentId::new(0)), Some(SegmentId::new(1))];

        // Act
        let actual = summarize_segments(&image, scaling, &labels, Estimation::default());

        // Assert
        assert_eq!(actual[1].position(), Position::new(2, 0));
    }

    #[test]
    fn test_summarize_segments_estimates_color_from_pixels() {
        // Arrange
        let image = image_with_half_transparent_pixel();

        // Act: both pixels in one segment.
        let actual = summarize_unscaled(&image, &[Some(SegmentId::new(0)); 2]);

        // Assert
        let color = actual[0].color().to_oklab();
        let estimate = Estimation::default().estimate(image.pixels()).unwrap();
        let expected = estimate.to_oklab();
        assert_eq!(
            [color.l, color.a, color.b],
            [expected.l, expected.a, expected.b]
        );
    }

    #[test]
    fn test_summarize_segments_weights_centroid_by_opacity() {
        // Act: both pixels in one segment.
        let actual = summarize_unscaled(
            &image_with_half_transparent_pixel(),
            &[Some(SegmentId::new(0)); 2],
        );

        // Assert: (0.25 * 1.0 + 0.75 * 0.5) / 1.5
        assert_approx_eq!(actual[0].centroid().x(), 0.625 / 1.5);
    }

    #[test]
    fn test_summarize_segments_positions_segment_on_pixel_of_its_color() {
        // Arrange: the white pixel above the centroid is as near as the black pixel below it.
        let image = image(&[
            [Some(BLACK), Some(WHITE), Some(BLACK)],
            [Some(BLACK), Some(BLACK), Some(BLACK)],
        ]);

        // Act
        let actual = summarize_unscaled(&image, &[Some(SegmentId::new(0)); 6]);

        // Assert
        assert_eq!(actual[0].position(), Position::new(1, 1));
    }

    #[test]
    fn test_summarize_segments_positions_segment_on_its_opaque_pixel() {
        // Arrange: the centroid of the two opaque pixels is the transparent pixel between them.
        let image = image(&[[Some(BLACK), None, Some(BLACK)]]);

        // Act
        let actual = summarize_unscaled(&image, &[Some(SegmentId::new(0)); 3]);

        // Assert
        assert_eq!(actual[0].position(), Position::new(0, 0));
    }

    #[test]
    fn test_summarize_segments_averages_radial_distance_over_pixels() {
        // Arrange
        let image = image(&[[Some(BLACK); 4]]);
        let labels = [Some(SegmentId::new(0)), None, None, Some(SegmentId::new(0))];

        // Act
        let actual = summarize_unscaled(&image, &labels);

        // Assert
        assert_approx_eq!(actual[0].radial_distance(), 0.375);
    }

    #[test]
    fn test_summarize_segments_weights_radial_distance_by_opacity() {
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
        let actual = summarize_unscaled(&image, &labels);

        // Assert: (1/3 * 1.0 + 0 * 0.5) / 1.5
        assert_approx_eq!(actual[0].radial_distance(), 2.0 / 9.0);
    }

    #[test]
    fn test_summarize_segments_drops_weightless_segments() {
        // Arrange
        let image = image(&[[Some(BLACK), None]]);
        let labels = [Some(SegmentId::new(0)), Some(SegmentId::new(1))];

        // Act
        let actual = summarize_unscaled(&image, &labels);

        // Assert
        assert_eq!(actual.len(), 1);
    }

    #[test]
    fn test_summarize_segments_skips_unlabeled_pixels() {
        // Act
        let actual = summarize_unscaled(
            &image_with_half_transparent_pixel(),
            &[Some(SegmentId::new(0)), None],
        );

        // Assert
        assert_eq!(actual[0].weight(), 1.0);
    }

    #[test]
    fn test_summarize_segments_without_labels() {
        // Act
        let actual = summarize_unscaled(&image_with_half_transparent_pixel(), &[None; 2]);

        // Assert
        assert!(actual.is_empty());
    }

    #[test]
    #[should_panic(expected = "the number of labels does not match the number of pixels")]
    fn test_summarize_segments_label_count_mismatch() {
        // Act
        let _ = summarize_unscaled(&image_with_half_transparent_pixel(), &[None]);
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
    #[case::corner(Position::new(0, 0), 0.450_694)]
    #[case::inner(Position::new(1, 1), 0.279_508)]
    fn test_radial_distance(#[case] position: Position, #[case] expected: f64) {
        // Act
        let actual = radial_distance(position, Size::new(4, 2));

        // Assert
        assert_approx_eq!(actual, expected);
    }
}
