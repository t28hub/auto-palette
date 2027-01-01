use super::{nearest::Nearest, problem::SelectionProblem};

/// The recoloring error weighted by importance minus the diversity of the picked colors.
///
/// These are the two features that best predicted the color themes people picked in ["Modeling
/// How People Extract Color Themes from Images"][paper] (Lin and Hanrahan, CHI 2013). Both are
/// weighted by how well the colors meet the mood, the error through the weights of the problem and
/// the diversity for each pick, so the lean toward the mood scales with the distances between the
/// colors.
///
/// [paper]: http://vis.stanford.edu/files/2013-ColorThemes-CHI.pdf
#[derive(Debug, Clone, Copy)]
pub(super) struct Objective {
    /// The coefficient of the diversity for each swatch after the first.
    diversity_coefficient: f64,
}

impl Default for Objective {
    fn default() -> Self {
        Self::new(Self::DIVERSITY_COEFFICIENT)
    }
}

impl Objective {
    /// The diversity coefficient for each swatch after the first, 0.3 for 6 swatches.
    const DIVERSITY_COEFFICIENT: f64 = 0.06;

    /// Creates the objective with a diversity coefficient for each swatch after the first.
    ///
    /// # Arguments
    /// * `diversity_coefficient` - The coefficient for each swatch after the first.
    ///
    /// # Returns
    /// The objective with the given coefficient.
    pub(super) const fn new(diversity_coefficient: f64) -> Self {
        Self {
            diversity_coefficient,
        }
    }

    /// Evaluates the recoloring error minus the diversity of some picked swatches.
    ///
    /// # Arguments
    /// * `problem` - The swatches to pick among.
    /// * `picked` - The picked candidates, as indices into the candidates, at least one.
    ///
    /// # Returns
    /// The cost of `picked`, lower for a better palette.
    pub(super) fn evaluate(&self, problem: &SelectionProblem, picked: &[usize]) -> f64 {
        // Each swatch is drawn with its nearest pick.
        let error: f64 = problem
            .weights()
            .iter()
            .zip(problem.distances())
            .map(|(weight, distances)| weight * find_nearest_distance(distances, picked.iter()))
            .sum();
        if picked.len() < 2 {
            return error;
        }

        // Each pick counts its distance to the nearest other pick, times its degree.
        let degrees = problem.degrees();
        let spread: f64 = picked
            .iter()
            .map(|&candidate| {
                let distances = problem.distances_from(candidate);
                let others = picked.iter().filter(|&&other| other != candidate);
                degrees[candidate] * find_nearest_distance(distances, others)
            })
            .sum();
        self.compute_cost(problem, error, spread, picked.len())
    }

    /// Evaluates adding each candidate to some picked swatches.
    ///
    /// # Arguments
    /// * `problem` - The swatches to pick among.
    /// * `picked` - The picked candidates, as indices into the candidates.
    ///
    /// # Returns
    /// The cost after adding each candidate, meaningful only for the ones not picked yet.
    pub(super) fn evaluate_additions(
        &self,
        problem: &SelectionProblem,
        picked: &[usize],
    ) -> Vec<f64> {
        let mut costs = vec![0.0; problem.candidates().len()];
        for (weight, distances) in problem.weights().iter().zip(problem.distances()) {
            let nearest = find_nearest_distance(distances, picked.iter());
            for (cost, distance) in costs.iter_mut().zip(distances) {
                *cost += weight * distance.min(nearest);
            }
        }

        if !picked.is_empty() {
            let degrees = problem.degrees();
            let neighbors = find_neighbors(problem, picked);
            for (candidate, cost) in costs.iter_mut().enumerate() {
                let distances = problem.distances_from(candidate);
                // The candidate comes last, as in `evaluate`, so that both round the same way.
                let mut spread = 0.0;
                for (&pick, neighbor) in picked.iter().zip(&neighbors) {
                    spread += degrees[pick] * neighbor.distance.min(distances[pick]);
                }
                spread += degrees[candidate] * find_nearest_distance(distances, picked.iter());
                *cost = self.compute_cost(problem, *cost, spread, picked.len() + 1);
            }
        }

        costs
    }

    /// Evaluates swapping each picked swatch for each candidate.
    ///
    /// # Arguments
    /// * `problem` - The swatches to pick among.
    /// * `picked` - The picked candidates, as indices into the candidates, at least one.
    ///
    /// # Returns
    /// A row for each pick, with the cost after swapping it for each candidate, meaningful only for
    /// the ones not picked yet.
    pub(super) fn evaluate_swaps(&self, problem: &SelectionProblem, picked: &[usize]) -> Vec<f64> {
        let mut costs = Self::compute_swap_errors(problem, picked);
        if picked.len() < 2 {
            return costs;
        }

        let candidate_count = problem.candidates().len();
        let neighbors = find_neighbors(problem, picked);
        for candidate in 0..candidate_count {
            let spreads = Self::compute_swap_spreads(problem, picked, &neighbors, candidate);
            for (row, spread) in costs.chunks_exact_mut(candidate_count).zip(spreads) {
                row[candidate] = self.compute_cost(problem, row[candidate], spread, picked.len());
            }
        }
        costs
    }

    /// Computes the recoloring error after swapping each picked swatch for each candidate.
    ///
    /// Scores a candidate against every pick in one pass over the swatches, as FastPAM1 does in
    /// ["Fast and Eager k-Medoids Clustering"][paper] (Schubert and Rousseeuw, 2021). Without a
    /// pick, only the swatches nearest to it move on, to their second nearest pick.
    ///
    /// [paper]: https://doi.org/10.1016/j.is.2021.101804
    ///
    /// # Arguments
    /// * `problem` - The swatches to pick among.
    /// * `picked` - The picked candidates, as indices into the candidates, at least one.
    ///
    /// # Returns
    /// A row for each pick, with the error after swapping it for each candidate, meaningful only
    /// for the ones not picked yet.
    fn compute_swap_errors(problem: &SelectionProblem, picked: &[usize]) -> Vec<f64> {
        let candidate_count = problem.candidates().len();
        // The error after adding each candidate, with every pick kept.
        let mut shared_errors = vec![0.0; candidate_count];
        // What removing each pick adds to that error.
        let mut errors = vec![0.0; picked.len() * candidate_count];
        for (weight, distances) in problem.weights().iter().zip(problem.distances()) {
            let nearest = Nearest::find(picked.iter().map(|&pick| distances[pick]));
            let row = &mut errors[nearest.slot * candidate_count..][..candidate_count];
            for ((error, shared_error), &distance) in
                row.iter_mut().zip(&mut shared_errors).zip(distances)
            {
                let kept_distance = distance.min(nearest.distance);
                let moved_distance = distance.min(nearest.second_distance);
                *shared_error += weight * kept_distance;
                *error += weight * (moved_distance - kept_distance);
            }
        }

        for row in errors.chunks_exact_mut(candidate_count) {
            for (error, shared_error) in row.iter_mut().zip(&shared_errors) {
                *error += shared_error;
            }
        }
        errors
    }

    /// Computes the sum of the distances between the picks after swapping each for a candidate.
    ///
    /// # Arguments
    /// * `problem` - The swatches to pick among.
    /// * `picked` - The picked candidates, as indices into the candidates, at least two.
    /// * `neighbors` - The other picks nearest to each pick, in the same order.
    /// * `candidate` - The candidate to swap in, as an index into the candidates.
    ///
    /// # Returns
    /// The sum for each pick swapped out, each distance times the degree of its pick.
    fn compute_swap_spreads(
        problem: &SelectionProblem,
        picked: &[usize],
        neighbors: &[Nearest],
        candidate: usize,
    ) -> Vec<f64> {
        let degrees = problem.degrees();
        let distances = problem.distances_from(candidate);

        // The sum with every pick kept.
        let mut shared_spread = 0.0;
        // What removing each pick changes in that sum.
        let mut spreads = vec![0.0; picked.len()];
        for (slot, (&pick, neighbor)) in picked.iter().zip(neighbors).enumerate() {
            let kept_spread = degrees[pick] * neighbor.distance.min(distances[pick]);
            let moved_spread = degrees[pick] * neighbor.second_distance.min(distances[pick]);
            shared_spread += kept_spread;
            spreads[slot] -= kept_spread;
            spreads[neighbor.slot] += moved_spread - kept_spread;
        }

        let nearest = Nearest::find(picked.iter().map(|&pick| distances[pick]));
        for (slot, spread) in spreads.iter_mut().enumerate() {
            *spread += shared_spread + degrees[candidate] * nearest.distance_without(slot);
        }
        spreads
    }

    /// Computes the cost from its two parts.
    ///
    /// # Arguments
    /// * `problem` - The swatches to pick among.
    /// * `error` - The recoloring error.
    /// * `spread` - The sum of the distances between the picks.
    /// * `picked_count` - The number of picks in the sum.
    ///
    /// # Returns
    /// The error minus the diversity.
    fn compute_cost(
        &self,
        problem: &SelectionProblem,
        error: f64,
        spread: f64,
        picked_count: usize,
    ) -> f64 {
        let coefficient = self.diversity_coefficient * (problem.count() - 1) as f64;
        error - coefficient * spread / picked_count as f64
    }
}

/// Finds the other picks nearest to each pick.
///
/// # Arguments
/// * `problem` - The swatches to pick among.
/// * `picked` - The picked candidates, as indices into the candidates.
///
/// # Returns
/// The nearest picks of each pick, in the same order.
fn find_neighbors(problem: &SelectionProblem, picked: &[usize]) -> Vec<Nearest> {
    picked
        .iter()
        .map(|&pick| {
            let distances = problem.distances_from(pick);
            Nearest::find(picked.iter().map(|&other| {
                // A pick is not its own neighbor.
                if other == pick {
                    f64::INFINITY
                } else {
                    distances[other]
                }
            }))
        })
        .collect()
}

/// Finds the smallest distance to some candidates.
///
/// # Arguments
/// * `distances` - The distance from one swatch to each candidate.
/// * `picked` - Some picked candidates, as indices into the candidates.
///
/// # Returns
/// The smallest distance to those candidates, infinite if there are none.
fn find_nearest_distance<'a>(distances: &[f64], picked: impl Iterator<Item = &'a usize>) -> f64 {
    let mut nearest = f64::INFINITY;
    for &candidate in picked {
        nearest = nearest.min(distances[candidate]);
    }
    nearest
}

#[cfg(test)]
mod tests {
    use std::ops::Range;

    use approx::assert_abs_diff_eq;
    use proptest::{collection::vec, prelude::*, sample::subsequence};

    use super::*;
    use crate::next::{
        swatch::ScoredSwatch,
        testing::{
            color::{BLACK, WHITE, color},
            palette::{points_on_line, scored_swatch},
        },
    };

    #[test]
    fn test_evaluate_weights_error_by_importance() {
        // Arrange
        let points = points_on_line(&[0.0, 1.0]);
        let problem = SelectionProblem::of_points(&points, &[3.0, 1.0], vec![0, 1], 1);

        // Act
        let actual = Objective::new(0.0).evaluate(&problem, &[0]);

        // Assert: a quarter of the importance is 1.0 away.
        assert_abs_diff_eq!(actual, 0.25, epsilon = 1e-6);
    }

    #[test]
    fn test_evaluate_counts_every_point() {
        // Arrange
        let points = points_on_line(&[0.0, 1.0, 1.0]);
        let problem = SelectionProblem::of_points(&points, &[2.0, 1.0, 1.0], vec![0, 1], 1);

        // Act
        let actual = Objective::new(0.0).evaluate(&problem, &[0]);

        // Assert
        assert_abs_diff_eq!(actual, 0.5, epsilon = 1e-6);
    }

    #[test]
    fn test_evaluate_subtracts_diversity() {
        // Arrange
        let points = points_on_line(&[0.0, 1.0]);
        let problem = SelectionProblem::of_points(&points, &[1.0, 1.0], vec![0, 1], 2);

        // Act
        let actual = Objective::new(0.5).evaluate(&problem, &[0, 1]);

        // Assert: no error, and each pick is 1.0 from the other.
        assert_abs_diff_eq!(actual, -0.5, epsilon = 1e-6);
    }

    #[test]
    fn test_evaluate_scales_diversity_by_count() {
        // Arrange: picking 3 points counts the diversity twice.
        let points = points_on_line(&[0.0, 1.0, 2.0]);
        let problem = SelectionProblem::of_points(&points, &[0.0, 1.0, 1.0], vec![0, 1, 2], 3);

        // Act
        let actual = Objective::new(0.5).evaluate(&problem, &[1, 2]);

        // Assert: no error, and each pick is 1.0 from the other.
        assert_abs_diff_eq!(actual, -1.0, epsilon = 1e-6);
    }

    #[test]
    fn test_evaluate_weights_diversity_by_degree() {
        // Arrange
        let black = scored_swatch(BLACK, 0.5);
        let white = ScoredSwatch {
            degree: 0.5,
            ..scored_swatch(WHITE, 0.5)
        };
        let problem = SelectionProblem::of_swatches(&[black, white], 2);

        // Act
        let actual = Objective::new(1.0).evaluate(&problem, &[0, 1]);

        // Assert
        // No error, and the picks 1.0 apart count fully and by half.
        assert_abs_diff_eq!(actual, -0.75, epsilon = 1e-6);
    }

    #[test]
    fn test_evaluate_additions_scores_other_candidates() {
        // Arrange
        let points = points_on_line(&[0.0, 1.0, 2.0]);
        let problem = SelectionProblem::of_points(&points, &[1.0, 1.0, 2.0], vec![0, 1, 2], 2);

        // Act
        let actual = Objective::new(0.0).evaluate_additions(&problem, &[0]);

        // Assert
        // The point left out is 1.0 away from its nearest pick.
        assert_eq!(actual[1..], [0.5, 0.25]);
    }

    #[test]
    fn test_evaluate_swaps_scores_other_candidate_for_each_pick() {
        // Arrange
        let points = points_on_line(&[0.0, 1.0, 3.0]);
        let problem = SelectionProblem::of_points(&points, &[2.0, 1.0, 1.0], vec![0, 1, 2], 2);

        // Act
        let actual = Objective::new(0.0).evaluate_swaps(&problem, &[0, 1]);

        // Assert
        // Without a pick, its point is 1.0 away from the other one.
        assert_eq!([actual[2], actual[5]], [0.5, 0.25]);
    }

    /// Generates swatches on a coarse grid of colors, so that many distances are equal.
    fn any_scored_swatch(ratio: Range<f64>) -> impl Strategy<Value = ScoredSwatch> {
        let color = (0..=4u8, 0..=4u8, 0..=4u8).prop_map(|(l, a, b)| {
            let [l, a, b] = [l, a, b].map(|step| f64::from(step) / 4.0);
            color(l, 0.2 * a, 0.2 * b)
        });
        (color, ratio, 0.1..=1.0).prop_map(|(color, ratio, degree)| ScoredSwatch {
            degree,
            ..scored_swatch(color, ratio)
        })
    }

    /// Generates problems with at least `min_picked` picks, in any order.
    ///
    /// Swatches too small to be picked lie among the others, so a candidate and its swatch can have
    /// different indices.
    fn any_problem(min_picked: usize) -> impl Strategy<Value = (SelectionProblem, Vec<usize>)> {
        // Only swatches with at least 2% of the largest importance can be picked.
        let eligible = vec(any_scored_swatch(0.1..1.0), 2..=12);
        let ineligible = vec(any_scored_swatch(0.0001..0.001), 0..=4);
        (eligible, ineligible).prop_flat_map(move |(eligible, ineligible)| {
            let candidate_count = eligible.len();
            let candidates: Vec<usize> = (0..candidate_count).collect();
            let picked = subsequence(candidates, min_picked..candidate_count).prop_shuffle();
            let scored_swatches = Just([eligible, ineligible].concat()).prop_shuffle();
            (scored_swatches, picked).prop_map(move |(scored_swatches, picked)| {
                let problem = SelectionProblem::of_swatches(&scored_swatches, candidate_count);
                assert_eq!(problem.candidates().len(), candidate_count);
                (problem, picked)
            })
        })
    }

    proptest! {
        #[test]
        fn test_evaluate_additions_matches_evaluate((problem, picked) in any_problem(0)) {
            // Arrange
            let objective = Objective::default();

            // Act
            let actual = objective.evaluate_additions(&problem, &picked);

            // Assert
            for (candidate, &cost) in actual.iter().enumerate() {
                if picked.contains(&candidate) {
                    continue;
                }
                let added = [&picked[..], &[candidate]].concat();
                prop_assert_eq!(cost, objective.evaluate(&problem, &added));
            }
        }

        #[test]
        fn test_evaluate_swaps_matches_evaluate((problem, picked) in any_problem(1)) {
            // Arrange
            let objective = Objective::default();

            // Act
            let actual = objective.evaluate_swaps(&problem, &picked);

            // Assert
            let candidate_count = problem.candidates().len();
            for (index, &cost) in actual.iter().enumerate() {
                let (slot, candidate) = (index / candidate_count, index % candidate_count);
                if picked.contains(&candidate) {
                    continue;
                }
                let mut swapped = picked.clone();
                swapped[slot] = candidate;
                assert_abs_diff_eq!(cost, objective.evaluate(&problem, &swapped), epsilon = 1e-12);
            }
        }
    }
}
