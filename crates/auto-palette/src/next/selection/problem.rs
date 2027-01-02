use super::nearest::Nearest;
use crate::next::{
    color::DeltaE,
    math::Vector,
    swatch::{ScoredSwatch, Swatch},
};

/// The swatches to pick among and how many to pick.
///
/// Turns the swatches into weights and distances, so that picking works on indices alone, and the
/// picks back into swatches.
#[derive(Debug)]
pub(crate) struct SelectionProblem {
    /// The swatches to pick among.
    swatches: Vec<Swatch>,
    /// The importance of each swatch times its degree, adding up to 1.0.
    weights: Vec<f64>,
    /// The distance from each swatch to each candidate, a row for each swatch.
    distances: Vec<f64>,
    /// The indices of the swatches that can be picked.
    candidates: Vec<usize>,
    /// How well each candidate meets the mood, from 0.0 to 1.0, in the same order.
    degrees: Vec<f64>,
    /// The number of swatches to pick.
    count: usize,
}

impl SelectionProblem {
    /// The formula for the difference between colors.
    const DELTA_E: DeltaE = DeltaE::Okr2;

    /// The part of a swatch's importance that does not depend on its saliency.
    const SALIENCY_OFFSET: f64 = 0.25;

    /// The smallest importance that a swatch needs to be picked, relative to the largest.
    const ELIGIBLE_RATIO: f64 = 0.02;

    /// Creates the problem of picking some of the swatches.
    ///
    /// Only the swatches that matter enough can be picked.
    ///
    /// # Arguments
    /// * `scored_swatches` - The swatches to pick among, with their scores.
    /// * `count` - The largest number of swatches to pick.
    ///
    /// # Returns
    /// The problem of picking `count` swatches, or all that can be picked if fewer.
    pub(crate) fn of_swatches(scored_swatches: &[ScoredSwatch], count: usize) -> Self {
        let mut importances: Vec<f64> = scored_swatches
            .iter()
            .map(|scored| {
                let saliency_factor = Self::SALIENCY_OFFSET + scored.swatch.saliency;
                scored.swatch.ratio() * saliency_factor
            })
            .collect();
        let candidates = Self::find_eligible(&importances);
        let degrees = candidates
            .iter()
            .map(|&index| scored_swatches[index].degree)
            .collect();
        let count = count.min(candidates.len());

        // Eligibility ignores the degrees, but the error counts each swatch by its degree too.
        for (importance, scored) in importances.iter_mut().zip(scored_swatches) {
            *importance *= scored.degree;
        }

        let swatches: Vec<Swatch> = scored_swatches.iter().map(|scored| scored.swatch).collect();
        let points: Vec<Vector<3>> = swatches
            .iter()
            .map(|swatch| Self::DELTA_E.embed(swatch.color()))
            .collect();
        Self::new(swatches, &points, &importances, candidates, degrees, count)
    }

    /// Creates the problem of picking among points, each standing for a black swatch.
    ///
    /// Every candidate meets the mood fully.
    ///
    /// # Arguments
    /// * `points` - The coordinates of each point.
    /// * `importances` - The importance of each point, in the same order.
    /// * `candidates` - The indices of the points that can be picked.
    /// * `count` - The number of points to pick, at most the number of candidates.
    ///
    /// # Returns
    /// The problem of picking `count` points among `candidates`.
    #[cfg(test)]
    pub(super) fn of_points(
        points: &[Vector<3>],
        importances: &[f64],
        candidates: Vec<usize>,
        count: usize,
    ) -> Self {
        use crate::next::testing::{color::BLACK, palette::swatch};

        let swatches = importances
            .iter()
            .map(|&importance| swatch(BLACK, importance))
            .collect();
        let degrees = vec![1.0; candidates.len()];
        Self::new(swatches, points, importances, candidates, degrees, count)
    }

    /// Creates the problem of picking among swatches embedded as points.
    ///
    /// # Arguments
    /// * `swatches` - The swatches to pick among.
    /// * `points` - The coordinates of each swatch, in the same order.
    /// * `importances` - The importance of each swatch, in the same order.
    /// * `candidates` - The indices of the swatches that can be picked.
    /// * `degrees` - How well each candidate meets the mood, from 0.0 to 1.0, in the same order.
    /// * `count` - The number of swatches to pick, at most the number of candidates.
    ///
    /// # Returns
    /// The problem of picking `count` swatches among `candidates`.
    fn new(
        swatches: Vec<Swatch>,
        points: &[Vector<3>],
        importances: &[f64],
        candidates: Vec<usize>,
        degrees: Vec<f64>,
        count: usize,
    ) -> Self {
        debug_assert!(count <= candidates.len());
        let total: f64 = importances.iter().sum();
        let weights = importances
            .iter()
            .map(|importance| importance / total)
            .collect();

        let mut distances = Vec::with_capacity(points.len() * candidates.len());
        for &point in points {
            for &index in &candidates {
                let other = points[index];
                distances.push(point.distance(other));
            }
        }

        Self {
            swatches,
            weights,
            distances,
            candidates,
            degrees,
            count,
        }
    }

    /// Finds the swatches that matter enough to be picked.
    ///
    /// # Arguments
    /// * `importances` - The importance of each swatch.
    ///
    /// # Returns
    /// Their indices in ascending order, at least one if there are any swatches.
    fn find_eligible(importances: &[f64]) -> Vec<usize> {
        let largest = importances.iter().copied().fold(0.0, f64::max);
        let smallest = Self::ELIGIBLE_RATIO * largest;
        importances
            .iter()
            .enumerate()
            .filter_map(|(index, &importance)| (importance >= smallest).then_some(index))
            .collect()
    }

    /// Assigns every swatch to its nearest pick.
    ///
    /// # Arguments
    /// * `picked` - The picked candidates, as indices into the candidates, at least one.
    ///
    /// # Returns
    /// The picked swatches, each with the total ratio and the mean saliency of the swatches assigned
    /// to it, the largest ratio first.
    pub(super) fn assign(&self, picked: &[usize]) -> Vec<Swatch> {
        let mut ratios = vec![0.0; picked.len()];
        let mut weighted_saliencies = vec![0.0; picked.len()];
        for (swatch, distances) in self.swatches.iter().zip(self.distances()) {
            let nearest = Nearest::find(picked.iter().map(|&pick| distances[pick]));
            ratios[nearest.slot] += swatch.ratio();
            weighted_saliencies[nearest.slot] += swatch.ratio() * swatch.saliency;
        }

        let mut assigned: Vec<Swatch> = picked
            .iter()
            .enumerate()
            .map(|(slot, &candidate)| {
                let swatch = self.swatches[self.candidates[candidate]];
                let ratio = ratios[slot];
                // A pick of the same color as an earlier one has no swatches assigned to it.
                let saliency = if ratio > 0.0 {
                    weighted_saliencies[slot] / ratio
                } else {
                    swatch.saliency
                };
                Swatch {
                    // Rounding can take the sum of the ratios just above 1.0.
                    ratio: ratio.min(1.0),
                    saliency,
                    ..swatch
                }
            })
            .collect();
        assigned.sort_by(|first, second| second.ratio().total_cmp(&first.ratio()));
        assigned
    }

    /// Returns the importance of each swatch times its degree.
    ///
    /// # Returns
    /// The weights, adding up to 1.0.
    #[inline]
    pub(super) fn weights(&self) -> &[f64] {
        &self.weights
    }

    /// Returns the distances from each swatch to each candidate.
    ///
    /// # Returns
    /// A row for each swatch, with a distance for each candidate. There must be a candidate.
    #[inline]
    pub(super) fn distances(&self) -> impl Iterator<Item = &[f64]> {
        self.distances.chunks_exact(self.candidates.len())
    }

    /// Returns the distances from a candidate to each candidate.
    ///
    /// # Arguments
    /// * `candidate` - The candidate, as an index into the candidates.
    ///
    /// # Returns
    /// A distance for each candidate.
    #[inline]
    pub(super) fn distances_from(&self, candidate: usize) -> &[f64] {
        let index = self.candidates[candidate];
        let candidate_count = self.candidates.len();
        &self.distances[index * candidate_count..][..candidate_count]
    }

    /// Returns the indices of the swatches that can be picked.
    ///
    /// # Returns
    /// The candidates in ascending order, at least one if there are any swatches.
    #[inline]
    pub(super) fn candidates(&self) -> &[usize] {
        &self.candidates
    }

    /// Returns how well each candidate meets the mood.
    ///
    /// # Returns
    /// A degree from 0.0 to 1.0 for each candidate, in the order of the candidates.
    #[inline]
    pub(super) fn degrees(&self) -> &[f64] {
        &self.degrees
    }

    /// Returns the number of swatches to pick.
    ///
    /// # Returns
    /// The count, at most the number of candidates.
    #[inline]
    pub(super) const fn count(&self) -> usize {
        self.count
    }
}

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;

    use super::*;
    use crate::next::{
        image::Position,
        testing::{
            color::{BLACK, color, gray},
            palette::{points_on_line, scored_swatch},
        },
    };

    /// Creates a gray that covers almost the whole image, beside a tiny color.
    fn gray_beside_tiny_color() -> [ScoredSwatch; 2] {
        [
            scored_swatch(gray(0.5), 0.999),
            scored_swatch(color(0.9, 0.1, 0.1), 0.001),
        ]
    }

    #[test]
    fn test_of_swatches_skips_color_under_eligible_ratio() {
        // Arrange
        let scored_swatches = gray_beside_tiny_color();

        // Act
        let actual = SelectionProblem::of_swatches(&scored_swatches, 2);

        // Assert
        assert_eq!(actual.candidates(), [0]);
    }

    #[test]
    fn test_of_swatches_limits_count_to_candidates() {
        // Arrange
        let scored_swatches = gray_beside_tiny_color();

        // Act
        let actual = SelectionProblem::of_swatches(&scored_swatches, 2);

        // Assert
        assert_eq!(actual.count(), 1);
    }

    #[test]
    fn test_of_swatches_weights_by_saliency() {
        // Arrange
        let mut plain = scored_swatch(gray(0.5), 0.5);
        plain.swatch.saliency = 0.0;
        let mut salient = scored_swatch(gray(0.9), 0.5);
        salient.swatch.saliency = 1.0;

        // Act
        let actual = SelectionProblem::of_swatches(&[plain, salient], 1);

        // Assert
        // The importances are 0.25 and 1.25 times the ratio.
        assert_abs_diff_eq!(actual.weights()[0], 0.25 / 1.5, epsilon = 1e-6);
        assert_abs_diff_eq!(actual.weights()[1], 1.25 / 1.5, epsilon = 1e-6);
    }

    #[test]
    fn test_of_swatches_keeps_many_small_colors() {
        // Arrange
        // Each color is far below 1% of the image.
        let scored_swatches: Vec<_> = (0..300)
            .map(|index| {
                let lightness = 0.2 + 0.6 * index as f64 / 299.0;
                scored_swatch(gray(lightness), 1.0 / 300.0)
            })
            .collect();

        // Act
        let actual = SelectionProblem::of_swatches(&scored_swatches, 4);

        // Assert
        assert_eq!(actual.candidates().len(), 300);
    }

    #[test]
    fn test_of_swatches_empty() {
        // Act
        let actual = SelectionProblem::of_swatches(&[], 6);

        // Assert
        assert_eq!(actual.count(), 0);
    }

    #[test]
    fn test_of_swatches_ignores_degrees_for_eligibility() {
        // Arrange
        let full_degree = scored_swatch(gray(0.5), 0.9);
        let zero_degree = ScoredSwatch {
            degree: 0.0,
            ..scored_swatch(gray(0.9), 0.1)
        };

        // Act
        let actual = SelectionProblem::of_swatches(&[full_degree, zero_degree], 2);

        // Assert
        assert_eq!(actual.candidates(), [0, 1]);
    }

    #[test]
    fn test_of_swatches_keeps_degrees_of_candidates() {
        // Arrange
        let [large, mut tiny] = gray_beside_tiny_color();
        tiny.degree = 0.5;
        let zero_degree = ScoredSwatch {
            degree: 0.0,
            ..scored_swatch(gray(0.9), 0.5)
        };

        // Act
        let actual = SelectionProblem::of_swatches(&[large, tiny, zero_degree], 2);

        // Assert
        assert_eq!(actual.degrees(), [1.0, 0.0]);
    }

    #[test]
    fn test_of_points_scales_weights() {
        // Act
        let actual =
            SelectionProblem::of_points(&points_on_line(&[0.0, 1.0]), &[3.0, 1.0], vec![0], 1);

        // Assert
        assert_eq!(actual.weights(), [0.75, 0.25]);
    }

    #[test]
    fn test_of_points_measures_distances_to_candidates() {
        // Arrange
        let points = points_on_line(&[0.0, 1.0, 3.0]);

        // Act
        let actual = SelectionProblem::of_points(&points, &[1.0; 3], vec![0, 2], 1);

        // Assert
        let rows: Vec<&[f64]> = actual.distances().collect();
        assert_eq!(rows, [[0.0, 3.0], [1.0, 2.0], [3.0, 0.0]]);
    }

    #[test]
    fn test_assign_shares_ratios_by_nearest_pick() {
        // Arrange
        // The blue is nearer the gray than the red.
        let scored_swatches = [
            scored_swatch(gray(0.5), 0.6),
            scored_swatch(color(0.5, 0.0, -0.1), 0.2),
            scored_swatch(color(0.5, 0.0, 0.1), 0.2),
        ];
        let problem = SelectionProblem::of_swatches(&scored_swatches, 2);

        // Act
        let actual = problem.assign(&[0, 2]);

        // Assert
        assert_abs_diff_eq!(actual[0].ratio(), 0.8, epsilon = 1e-6);
        assert_abs_diff_eq!(actual[1].ratio(), 0.2, epsilon = 1e-6);
    }

    #[test]
    fn test_assign_counts_ratio_of_ineligible_color() {
        // Arrange
        let scored_swatches = gray_beside_tiny_color();
        let problem = SelectionProblem::of_swatches(&scored_swatches, 1);

        // Act
        let actual = problem.assign(&[0]);

        // Assert
        assert_abs_diff_eq!(actual[0].ratio(), 1.0, epsilon = 1e-6);
    }

    #[test]
    fn test_assign_keeps_ratios_of_filtered_swatches() {
        // Arrange
        // The ratios add up to 0.4, as for swatches left after filtering.
        let scored_swatches = [scored_swatch(gray(0.5), 0.3), scored_swatch(gray(0.9), 0.1)];
        let problem = SelectionProblem::of_swatches(&scored_swatches, 2);

        // Act
        let actual = problem.assign(&[0, 1]);

        // Assert
        assert_abs_diff_eq!(actual[0].ratio(), 0.3, epsilon = 1e-6);
        assert_abs_diff_eq!(actual[1].ratio(), 0.1, epsilon = 1e-6);
    }

    #[test]
    fn test_assign_limits_ratio_to_one() {
        // Arrange
        // Adding 1/9 nine times gives 1.0000000000000002.
        let scored_swatches = [scored_swatch(gray(0.5), 1.0 / 9.0); 9];
        let problem = SelectionProblem::of_swatches(&scored_swatches, 1);

        // Act
        let actual = problem.assign(&[0]);

        // Assert
        assert_eq!(actual[0].ratio(), 1.0);
    }

    #[test]
    fn test_assign_keeps_position_of_pick() {
        // Arrange
        let mut black = scored_swatch(BLACK, 1.0);
        black.swatch.position = Position::new(3, 4);
        let problem = SelectionProblem::of_swatches(&[black], 1);

        // Act
        let actual = problem.assign(&[0]);

        // Assert
        assert_eq!(actual[0].position(), Position::new(3, 4));
    }

    #[test]
    fn test_assign_averages_saliency_by_ratio() {
        // Arrange
        // The ratios add up to 0.5, so the mean must divide by their sum.
        let mut plain = scored_swatch(gray(0.5), 0.375);
        plain.swatch.saliency = 0.0;
        let mut salient = scored_swatch(gray(0.9), 0.125);
        salient.swatch.saliency = 1.0;
        let problem = SelectionProblem::of_swatches(&[plain, salient], 1);

        // Act
        let actual = problem.assign(&[0]);

        // Assert
        assert_eq!(actual[0].saliency, 0.25);
    }

    #[test]
    fn test_assign_keeps_saliency_of_pick_without_swatches() {
        // Arrange
        // Every swatch goes to the first of two picks of the same color.
        let problem = SelectionProblem::of_swatches(&[scored_swatch(BLACK, 0.5); 2], 2);

        // Act
        let actual = problem.assign(&[0, 1]);

        // Assert
        assert_eq!((actual[1].ratio(), actual[1].saliency), (0.0, 0.5));
    }

    #[test]
    fn test_assign_orders_swatches_by_ratio() {
        // Arrange
        // The first pick stands for less of the image.
        let scored_swatches = [
            scored_swatch(gray(0.5), 0.4),
            scored_swatch(color(0.5, 0.1, 0.0), 0.6),
        ];
        let problem = SelectionProblem::of_swatches(&scored_swatches, 2);

        // Act
        let actual = problem.assign(&[0, 1]);

        // Assert
        assert_eq!(actual[0].color(), color(0.5, 0.1, 0.0));
    }

    #[test]
    fn test_distances_from() {
        // Arrange
        let points = points_on_line(&[0.0, 1.0, 3.0]);
        let problem = SelectionProblem::of_points(&points, &[1.0; 3], vec![0, 2], 1);

        // Act: the second candidate is the swatch at 3.0.
        let actual = problem.distances_from(1);

        // Assert
        assert_eq!(actual, [3.0, 0.0]);
    }
}
