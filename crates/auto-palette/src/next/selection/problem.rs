use crate::next::{
    color::DeltaE,
    math::{DistanceMetric, Vector},
    swatch::Swatch,
};

/// The swatches to pick among and how many to pick.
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
    /// * `swatches` - The swatches to pick among.
    /// * `saliencies` - The saliency of each swatch, from 0.0 to 1.0, in the same order.
    /// * `degrees` - How well each swatch meets the mood, from 0.0 to 1.0, in the same order.
    /// * `count` - The largest number of swatches to pick.
    ///
    /// # Returns
    /// The problem of picking `count` swatches, or all that can be picked if fewer.
    pub(crate) fn of_swatches(
        swatches: Vec<Swatch>,
        saliencies: &[f64],
        degrees: &[f64],
        count: usize,
    ) -> Self {
        debug_assert_eq!(swatches.len(), saliencies.len());
        debug_assert_eq!(swatches.len(), degrees.len());
        let mut importances: Vec<f64> = swatches
            .iter()
            .zip(saliencies)
            .map(|(swatch, &saliency)| {
                let saliency_factor = Self::SALIENCY_OFFSET + saliency;
                swatch.ratio() * saliency_factor
            })
            .collect();
        let candidates = Self::find_eligible(&importances);
        let candidate_degrees = candidates.iter().map(|&index| degrees[index]).collect();
        let count = count.min(candidates.len());

        // Eligibility ignores the degrees, but the error counts each swatch by its degree too.
        for (importance, degree) in importances.iter_mut().zip(degrees) {
            *importance *= degree;
        }

        let points: Vec<Vector<3>> = swatches
            .iter()
            .map(|swatch| Self::DELTA_E.embed(swatch.color()))
            .collect();
        Self::new(
            swatches,
            &points,
            &importances,
            candidates,
            candidate_degrees,
            count,
        )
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
                distances.push(point.distance(other, DistanceMetric::Euclidean));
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
    /// The picked swatches with their shares of all the swatches, the largest ratio first. The
    /// earlier pick comes first on a tie.
    pub(super) fn assign(&self, picked: &[usize]) -> Vec<Swatch> {
        let mut ratios = vec![0.0; picked.len()];
        for (swatch, distances) in self.swatches.iter().zip(self.distances()) {
            // A tie goes to the earlier pick.
            let mut nearest = 0;
            let mut smallest = f64::INFINITY;
            for (slot, &candidate) in picked.iter().enumerate() {
                let distance = distances[candidate];
                if distance < smallest {
                    smallest = distance;
                    nearest = slot;
                }
            }
            ratios[nearest] += swatch.ratio();
        }

        let total: f64 = self.swatches.iter().map(Swatch::ratio).sum();
        let mut assigned: Vec<Swatch> = picked
            .iter()
            .zip(&ratios)
            .map(|(&candidate, &ratio)| {
                let swatch = self.swatches[self.candidates[candidate]];
                Swatch::new(swatch.color(), swatch.position(), ratio / total)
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
        let size = self.candidates.len();
        &self.distances[index * size..][..size]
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
    use super::*;
    use crate::{
        assert_approx_eq,
        next::{
            image::Position,
            testing::{
                color::{BLACK, color, gray},
                palette::{points_on_line, swatch},
            },
        },
    };

    /// Creates a gray that covers almost the whole image, beside a tiny color.
    fn gray_beside_tiny_color() -> Vec<Swatch> {
        vec![
            swatch(gray(0.5), 0.999),
            swatch(color(0.9, 0.1, 0.1), 0.001),
        ]
    }

    #[test]
    fn test_of_swatches_skips_color_under_eligible_ratio() {
        // Arrange
        let swatches = gray_beside_tiny_color();
        let saliencies = [0.5; 2];

        // Act
        let actual = SelectionProblem::of_swatches(swatches, &saliencies, &[1.0; 2], 2);

        // Assert
        assert_eq!(actual.candidates(), [0]);
    }

    #[test]
    fn test_of_swatches_limits_count_to_candidates() {
        // Arrange
        let swatches = gray_beside_tiny_color();
        let saliencies = [0.5; 2];

        // Act
        let actual = SelectionProblem::of_swatches(swatches, &saliencies, &[1.0; 2], 2);

        // Assert
        assert_eq!(actual.count(), 1);
    }

    #[test]
    fn test_of_swatches_weights_by_saliency() {
        // Arrange: the same ratio, with saliencies 0.0 and 1.0.
        let swatches = vec![swatch(gray(0.5), 0.5), swatch(gray(0.9), 0.5)];
        let saliencies = [0.0, 1.0];

        // Act
        let actual = SelectionProblem::of_swatches(swatches, &saliencies, &[1.0; 2], 1);

        // Assert: 0.25 against 1.25.
        assert_approx_eq!(actual.weights()[0], 0.25 / 1.5);
        assert_approx_eq!(actual.weights()[1], 1.25 / 1.5);
    }

    #[test]
    fn test_of_swatches_keeps_many_small_colors() {
        // Arrange: each color is far below 1% of the image.
        let swatches: Vec<_> = (0..300)
            .map(|index| {
                let lightness = 0.2 + 0.6 * index as f64 / 299.0;
                swatch(gray(lightness), 1.0 / 300.0)
            })
            .collect();
        let saliencies = [0.5; 300];

        // Act
        let actual = SelectionProblem::of_swatches(swatches, &saliencies, &[1.0; 300], 4);

        // Assert
        assert_eq!(actual.candidates().len(), 300);
    }

    #[test]
    fn test_of_swatches_empty() {
        // Act
        let actual = SelectionProblem::of_swatches(Vec::new(), &[], &[], 6);

        // Assert
        assert_eq!(actual.count(), 0);
    }

    #[test]
    fn test_of_swatches_ignores_degrees_for_eligibility() {
        // Arrange
        let swatches = vec![swatch(gray(0.5), 0.9), swatch(gray(0.9), 0.1)];
        let saliencies = [0.5; 2];

        // Act
        let actual = SelectionProblem::of_swatches(swatches, &saliencies, &[1.0, 0.0], 2);

        // Assert
        assert_eq!(actual.candidates(), [0, 1]);
    }

    #[test]
    fn test_of_swatches_keeps_degrees_of_candidates() {
        // Arrange
        let mut swatches = gray_beside_tiny_color();
        swatches.push(swatch(gray(0.9), 0.5));
        let saliencies = [0.5; 3];

        // Act
        let actual = SelectionProblem::of_swatches(swatches, &saliencies, &[1.0, 0.5, 0.0], 2);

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
        // Arrange: the blue is nearer the gray than the red.
        let swatches = vec![
            swatch(gray(0.5), 0.6),
            swatch(color(0.5, 0.0, -0.1), 0.2),
            swatch(color(0.5, 0.0, 0.1), 0.2),
        ];
        let saliencies = [0.5; 3];
        let problem = SelectionProblem::of_swatches(swatches, &saliencies, &[1.0; 3], 2);

        // Act
        let actual = problem.assign(&[0, 2]);

        // Assert
        assert_approx_eq!(actual[0].ratio(), 0.8);
        assert_approx_eq!(actual[1].ratio(), 0.2);
    }

    #[test]
    fn test_assign_counts_ratio_of_ineligible_color() {
        // Arrange
        let swatches = gray_beside_tiny_color();
        let saliencies = [0.5; 2];
        let problem = SelectionProblem::of_swatches(swatches, &saliencies, &[1.0; 2], 1);

        // Act
        let actual = problem.assign(&[0]);

        // Assert
        assert_approx_eq!(actual[0].ratio(), 1.0);
    }

    #[test]
    fn test_assign_scales_ratios_by_total() {
        // Arrange: the ratios add up to 0.4, as for swatches left after filtering.
        let swatches = vec![swatch(gray(0.5), 0.3), swatch(gray(0.9), 0.1)];
        let saliencies = [0.5; 2];
        let problem = SelectionProblem::of_swatches(swatches, &saliencies, &[1.0; 2], 2);

        // Act
        let actual = problem.assign(&[0, 1]);

        // Assert
        assert_approx_eq!(actual[0].ratio(), 0.75);
        assert_approx_eq!(actual[1].ratio(), 0.25);
    }

    #[test]
    fn test_assign_keeps_position_of_pick() {
        // Arrange
        let swatches = vec![Swatch::new(BLACK, Position::new(3, 4), 1.0)];
        let problem = SelectionProblem::of_swatches(swatches, &[0.5], &[1.0], 1);

        // Act
        let actual = problem.assign(&[0]);

        // Assert
        assert_eq!(actual[0].position(), Position::new(3, 4));
    }

    #[test]
    fn test_assign_orders_swatches_by_ratio() {
        // Arrange: the first pick stands for less of the image.
        let swatches = vec![swatch(gray(0.5), 0.4), swatch(color(0.5, 0.1, 0.0), 0.6)];
        let saliencies = [0.5; 2];
        let problem = SelectionProblem::of_swatches(swatches, &saliencies, &[1.0; 2], 2);

        // Act
        let actual = problem.assign(&[0, 1]);

        // Assert
        assert_eq!(actual[0].color().to_oklab().a, 0.1);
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
