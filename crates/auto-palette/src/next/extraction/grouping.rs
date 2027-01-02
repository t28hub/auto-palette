use super::{
    centroid::Centroid,
    clustering::{Agglomerative, ClusteringAlgorithm, Linkage},
    group::SegmentGroup,
    point::Point,
    segment::Segment,
    tolerance::ColorTolerance,
};
use crate::next::color::DeltaE;

/// A method that groups segments of similar colors.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Grouping {
    /// The formula for the difference between colors.
    delta_e: DeltaE,
    /// The clustering of the colors, embedded so that the difference is the distance.
    clustering: ClusteringAlgorithm,
}

impl Default for Grouping {
    fn default() -> Self {
        let tolerance = ColorTolerance::default();
        let agglomerative = Agglomerative::new(Linkage::Complete, tolerance.threshold())
            .expect("the threshold is a positive normal number");
        Self {
            delta_e: tolerance.delta_e(),
            clustering: ClusteringAlgorithm::Agglomerative(agglomerative),
        }
    }
}

impl Grouping {
    /// Groups segments of similar colors.
    ///
    /// # Arguments
    /// * `segments` - The segments of an image.
    /// * `scores` - How much each segment stands out, in the same order.
    ///
    /// # Returns
    /// The groups of segments in a fixed order.
    ///
    /// # Panics
    /// Panics if the number of `scores` does not match the number of `segments`.
    pub(crate) fn group(&self, segments: &[Segment], scores: &[f64]) -> Vec<SegmentGroup> {
        assert_eq!(
            scores.len(),
            segments.len(),
            "the number of scores does not match the number of segments"
        );

        let points = self.embed(segments);
        let clusters = self.clustering.cluster(&points);
        clusters
            .iter()
            .map(|cluster| {
                let mut ids = Vec::with_capacity(cluster.members().len());
                let mut centroid = Centroid::default();
                let mut weighted_saliency = 0.0;
                for &member in cluster.members() {
                    let segment = segments[member];
                    let point = Point::new(segment.color(), segment.centroid(), segment.weight());
                    ids.push(segment.id());
                    centroid.add(point);
                    weighted_saliency += segment.weight() * scores[member];
                }

                let medoid = segments[cluster.find_medoid(&points)];
                let mean = centroid.point().expect("a segment has weight");
                SegmentGroup {
                    segments: ids,
                    color: medoid.color(),
                    centroid: mean.normalized_position(),
                    weight: mean.weight(),
                    saliency: weighted_saliency / mean.weight(),
                }
            })
            .collect()
    }

    /// Embeds the color of each segment where the difference is the Euclidean distance.
    ///
    /// # Arguments
    /// * `segments` - The segments of an image.
    ///
    /// # Returns
    /// The embedded color of each segment with its weight, in the same order.
    fn embed(&self, segments: &[Segment]) -> Vec<Point<3>> {
        segments
            .iter()
            .map(|segment| {
                let coordinates = self.delta_e.embed(segment.color());
                Point::of_vector(coordinates, segment.weight())
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;
    use rstest::rstest;

    use super::*;
    use crate::next::{
        color::Color,
        image::NormalizedPosition,
        math::SplitMix64,
        testing::{
            color::{color, gray},
            extraction::{cluster_naively, segment},
        },
    };

    /// Creates segments of random colors close enough to merge, with random weights.
    fn random_segments(count: usize) -> Vec<Segment> {
        let mut random = SplitMix64::new(7);
        (0..count)
            .map(|_| {
                let l = 0.5 + 0.05 * random.next_f64();
                let a = 0.025 * random.next_f64() - 0.0125;
                let b = 0.025 * random.next_f64() - 0.0125;
                let weight = 0.5 + random.next_f64();
                segment(color(l, a, b), weight)
            })
            .collect()
    }

    /// Measures the largest ΔEOKr2 between the colors of two clusters.
    fn measure_farthest_naively(colors: &[Color], first: &[usize], second: &[usize]) -> f64 {
        let mut farthest: f64 = 0.0;
        for &member in first {
            for &other in second {
                let difference = DeltaE::Okr2.difference(colors[member], colors[other]);
                farthest = farthest.max(difference);
            }
        }
        farthest
    }

    #[test]
    fn test_default_clusters_like_naive_complete_linkage() {
        // Arrange
        let segments = random_segments(150);
        let grouping = Grouping::default();
        let points = grouping.embed(&segments);

        // Act
        let actual = grouping.clustering.cluster(&points);

        // Assert
        let colors: Vec<Color> = segments.iter().map(|segment| segment.color()).collect();
        let measure =
            |first: &[usize], second: &[usize]| measure_farthest_naively(&colors, first, second);
        let expected = cluster_naively(colors.len(), 0.02, measure);
        let members: Vec<Vec<usize>> = actual
            .iter()
            .map(|cluster| cluster.members().to_vec())
            .collect();
        assert_eq!(members, expected);
    }

    #[rstest]
    #[case::under(0.0095, 1)]
    #[case::over(0.0105, 2)]
    fn test_group_merges_colors_up_to_acceptability(#[case] a: f64, #[case] expected: usize) {
        // Arrange: the a difference doubles in ΔEOKr2.
        let segments = [
            segment(color(0.5, 0.0, 0.0), 1.0),
            segment(color(0.5, a, 0.0), 1.0),
        ];

        // Act
        let actual = Grouping::default().group(&segments, &[0.0; 2]);

        // Assert
        assert_eq!(actual.len(), expected);
    }

    #[test]
    fn test_group_sums_weights() {
        // Arrange
        let segments = [segment(gray(0.5), 1.0), segment(gray(0.505), 3.0)];

        // Act
        let actual = Grouping::default().group(&segments, &[0.0; 2]);

        // Assert
        assert_eq!(actual[0].weight, 4.0);
    }

    #[test]
    fn test_group_averages_saliency_by_weight() {
        // Arrange
        let segments = [segment(gray(0.5), 1.0), segment(gray(0.505), 3.0)];

        // Act
        let actual = Grouping::default().group(&segments, &[0.2, 0.6]);

        // Assert
        assert_abs_diff_eq!(actual[0].saliency, 0.5, epsilon = 1e-6);
    }

    #[test]
    fn test_group_averages_centroid_by_weight() {
        // Arrange
        let segments = [
            Segment::new(gray(0.5), NormalizedPosition::new(0.2, 0.4), 1.0, 0.0),
            Segment::new(gray(0.505), NormalizedPosition::new(0.6, 0.8), 3.0, 0.0),
        ];

        // Act
        let actual = Grouping::default().group(&segments, &[0.0; 2]);

        // Assert
        assert_abs_diff_eq!(actual[0].centroid.x(), 0.5, epsilon = 1e-6);
        assert_abs_diff_eq!(actual[0].centroid.y(), 0.7, epsilon = 1e-6);
    }

    #[test]
    fn test_group_takes_color_of_medoid() {
        // Arrange
        let segments = [
            segment(gray(0.5), 1.0),
            segment(gray(0.505), 1.0),
            segment(gray(0.51), 1.0),
        ];

        // Act
        let actual = Grouping::default().group(&segments, &[0.0; 3]);

        // Assert
        assert_eq!(actual[0].color, gray(0.505));
    }

    #[test]
    fn test_group_empty() {
        // Act
        let actual = Grouping::default().group(&[], &[]);

        // Assert
        assert!(actual.is_empty());
    }

    #[test]
    #[should_panic(expected = "the number of scores does not match the number of segments")]
    fn test_group_rejects_scores_of_other_count() {
        // Arrange
        let segments = [segment(gray(0.5), 1.0)];

        // Act
        Grouping::default().group(&segments, &[]);
    }
}
