use super::{objective::Objective, problem::SelectionProblem};
use crate::next::{math::SplitMix64, query::Effort, swatch::Swatch};

/// A way to pick the swatches that best stand for an image.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Strategy {
    /// Swaps picks while the cost drops, from one or more starts ([`HillClimbing`]).
    HillClimbing(HillClimbing),
}

impl From<Effort> for Strategy {
    fn from(effort: Effort) -> Self {
        let objective = Objective::default();
        match effort {
            // Matches the best of 3,000 random starts for 84% of palettes at 16 swatches, 37% with 10.
            Effort::High => Self::HillClimbing(HillClimbing::new(objective, 100)),
            // As many random starts as Lin and Hanrahan.
            Effort::Medium => Self::HillClimbing(HillClimbing::new(objective, 10)),
            Effort::Low => Self::HillClimbing(HillClimbing::new(objective, 0)),
        }
    }
}

impl Strategy {
    /// Applies the strategy to a problem.
    ///
    /// Every swatch joins its nearest pick, so the ratios keep their total.
    ///
    /// # Arguments
    /// * `problem` - The swatches to pick among.
    ///
    /// # Returns
    /// The picked swatches, the largest ratio first, and none if there is nothing to pick.
    pub(crate) fn apply(&self, problem: &SelectionProblem) -> Vec<Swatch> {
        let count = problem.count();
        if count == 0 {
            return Vec::new();
        }
        // Every candidate fits, so there is nothing to choose between.
        if count == problem.candidates().len() {
            let picked: Vec<usize> = (0..count).collect();
            return problem.assign(&picked);
        }

        let picked = match self {
            Self::HillClimbing(hill_climbing) => hill_climbing.minimize(problem),
        };
        problem.assign(&picked)
    }
}

/// Swaps one pick at a time while the cost drops, and keeps the best result of several starts.
///
/// A start can end where no single swap helps, although other picks cost less. Lin and Hanrahan
/// therefore climb from several random starts in ["Modeling How People Extract Color Themes from
/// Images"][paper] (CHI 2013). One start here is greedy, so more starts never raise the cost.
///
/// [paper]: http://vis.stanford.edu/files/2013-ColorThemes-CHI.pdf
#[derive(Debug, Clone, Copy)]
pub(crate) struct HillClimbing {
    /// The cost to lower.
    objective: Objective,
    /// The largest number of swaps from each start.
    max_swaps: usize,
    /// The number of random starts besides the greedy one.
    random_starts: usize,
}

impl HillClimbing {
    /// The smallest drop in cost that counts, so that rounding alone never changes the picks.
    const IMPROVEMENT: f64 = 1e-12;

    /// The largest number of swaps, far above the 20 or so that images needed.
    const DEFAULT_MAX_SWAPS: usize = 100;

    /// Creates the strategy that lowers a cost.
    ///
    /// # Arguments
    /// * `objective` - The cost to lower.
    /// * `random_starts` - The number of random starts besides the greedy one.
    ///
    /// # Returns
    /// The strategy with the given cost and starts.
    const fn new(objective: Objective, random_starts: usize) -> Self {
        Self {
            objective,
            max_swaps: Self::DEFAULT_MAX_SWAPS,
            random_starts,
        }
    }

    /// Finds picks with a low cost, the best that any start leads to.
    ///
    /// # Arguments
    /// * `problem` - The swatches to pick among.
    ///
    /// # Returns
    /// The picked candidates, as indices into the candidates, always the same for a problem.
    fn minimize(&self, problem: &SelectionProblem) -> Vec<usize> {
        /// The seed of the random starts.
        const SEED: u64 = 0;

        let start = self.pick_greedily(problem);
        // A single greedy pick already costs the least of all candidates.
        if problem.count() == 1 {
            return start;
        }

        let mut best = self.swap_while_improving(problem, start);
        let mut lowest = self.objective.evaluate(problem, &best);

        let mut random = SplitMix64::new(SEED);
        for _ in 0..self.random_starts {
            let start = pick_randomly(problem, &mut random);
            let picked = self.swap_while_improving(problem, start);
            let cost = self.objective.evaluate(problem, &picked);
            if cost < lowest - Self::IMPROVEMENT {
                lowest = cost;
                best = picked;
            }
        }
        best
    }

    /// Picks candidates one by one, each lowering the cost the most.
    ///
    /// # Arguments
    /// * `problem` - The swatches to pick among.
    ///
    /// # Returns
    /// The picked candidates, as indices into the candidates, in the order picked.
    fn pick_greedily(&self, problem: &SelectionProblem) -> Vec<usize> {
        let count = problem.count();
        let mut picked = Vec::with_capacity(count);
        for _ in 0..count {
            let costs = self.objective.evaluate_additions(problem, &picked);
            let (_, candidate) =
                find_lowest(&costs, problem.candidates().len(), &picked, f64::INFINITY)
                    .expect("a candidate is left to pick");
            picked.push(candidate);
        }
        picked
    }

    /// Swaps one pick for another candidate while a swap lowers the cost, up to `max_swaps` times.
    ///
    /// # Arguments
    /// * `problem` - The swatches to pick among.
    /// * `picked` - The picked candidates, as indices into the candidates, at least one.
    ///
    /// # Returns
    /// The picked candidates after the last swap that lowered the cost.
    fn swap_while_improving(
        &self,
        problem: &SelectionProblem,
        mut picked: Vec<usize>,
    ) -> Vec<usize> {
        for _ in 0..self.max_swaps {
            let Some(swap) = self.find_best_swap(problem, &picked) else {
                break;
            };
            picked[swap.slot] = swap.candidate;
        }
        picked
    }

    /// Finds the swap of one pick for another candidate that lowers the cost the most.
    ///
    /// # Arguments
    /// * `problem` - The swatches to pick among.
    /// * `picked` - The picked candidates, as indices into the candidates, at least one.
    ///
    /// # Returns
    /// The swap, the first one on a tie, or `None` if no swap lowers the cost.
    fn find_best_swap(&self, problem: &SelectionProblem, picked: &[usize]) -> Option<Swap> {
        let limit = self.objective.evaluate(problem, picked) - Self::IMPROVEMENT;
        let costs = self.objective.evaluate_swaps(problem, picked);
        let (slot, candidate) = find_lowest(&costs, problem.candidates().len(), picked, limit)?;
        Some(Swap { slot, candidate })
    }
}

/// Picks distinct candidates at random, each set of picks as likely as any other.
///
/// # Arguments
/// * `problem` - The swatches to pick among.
/// * `random` - The random number generator.
///
/// # Returns
/// The picked candidates, as indices into the candidates.
fn pick_randomly(problem: &SelectionProblem, random: &mut SplitMix64) -> Vec<usize> {
    let count = problem.count();
    let mut shuffled: Vec<usize> = (0..problem.candidates().len()).collect();
    // A Fisher-Yates shuffle that stops once the picks are drawn.
    for slot in 0..count {
        let offset = random.next_index(shuffled.len() - slot);
        shuffled.swap(slot, slot + offset);
    }
    shuffled.truncate(count);
    shuffled
}

/// A swap of one pick for another candidate.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Swap {
    /// The place of the pick to swap out, as an index into the picks.
    slot: usize,
    /// The candidate to swap in, as an index into the candidates.
    candidate: usize,
}

/// Finds the lowest cost of a candidate that is not picked yet.
///
/// # Arguments
/// * `costs` - The cost of each candidate, in one or more rows.
/// * `candidate_count` - The number of candidates, which is the length of a row.
/// * `picked` - The picked candidates, as indices into the candidates.
/// * `limit` - The value that the cost must be under.
///
/// # Returns
/// The row and the candidate of the lowest cost, the first one on a tie, or `None` if no cost is
/// under `limit`.
fn find_lowest(
    costs: &[f64],
    candidate_count: usize,
    picked: &[usize],
    limit: f64,
) -> Option<(usize, usize)> {
    let mut lowest = limit;
    let mut best = None;
    for (row, costs) in costs.chunks_exact(candidate_count).enumerate() {
        for (candidate, &cost) in costs.iter().enumerate() {
            if cost >= lowest || picked.contains(&candidate) {
                continue;
            }
            lowest = cost;
            best = Some((row, candidate));
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;

    use super::*;
    use crate::next::{
        swatch::ScoredSwatch,
        testing::{
            color::{BLACK, WHITE, color, gray},
            palette::{points_on_line, scored_swatch},
        },
    };

    /// Creates the problem of picking one of three points on a line.
    ///
    /// The middle point is the nearest to the others.
    fn three_on_a_line() -> SelectionProblem {
        let points = points_on_line(&[0.0, 1.0, 2.0]);
        SelectionProblem::of_points(&points, &[1.0; 3], vec![0, 1, 2], 1)
    }

    /// Hill climbing from greedy picks alone, with the recoloring error as the cost.
    const NO_DIVERSITY: HillClimbing = HillClimbing::new(Objective::new(0.0), 0);

    /// Creates the problem of picking three of five points on a line, which traps greedy picks.
    ///
    /// From the greedy picks at 0, 2, and 7, the distances add up to 3. No single swap lowers that,
    /// but the points at 1, 4, and 7 take it down to 2.
    fn greedy_trap() -> SelectionProblem {
        let points = points_on_line(&[0.0, 1.0, 2.0, 4.0, 7.0]);
        SelectionProblem::of_points(&points, &[1.0; 5], vec![0, 1, 2, 3, 4], 3)
    }

    /// Creates the problem of picking among a large gray, a blue, and a red of the same ratio.
    fn gray_between(blue_saliency: f64, red_saliency: f64, count: usize) -> SelectionProblem {
        let gray = ScoredSwatch {
            saliency: 0.0,
            ..scored_swatch(gray(0.5), 0.6)
        };
        let blue = ScoredSwatch {
            saliency: blue_saliency,
            ..scored_swatch(color(0.5, 0.0, -0.1), 0.2)
        };
        let red = ScoredSwatch {
            saliency: red_saliency,
            ..scored_swatch(color(0.5, 0.0, 0.1), 0.2)
        };
        SelectionProblem::of_swatches(&[gray, blue, red], count)
    }

    /// Creates the problem of picking 3 among two similar blues and two small colors far from both.
    fn similar_blues() -> SelectionProblem {
        let scored_swatches = [
            scored_swatch(color(0.6, 0.0, -0.1), 0.5),
            scored_swatch(color(0.6, 0.0, -0.13), 0.4),
            scored_swatch(color(0.6, 0.1, 0.05), 0.05),
            scored_swatch(color(0.3, -0.08, 0.06), 0.05),
        ];
        SelectionProblem::of_swatches(&scored_swatches, 3)
    }

    /// Reads the b value of each swatch.
    fn read_b(swatches: &[Swatch]) -> Vec<f64> {
        swatches
            .iter()
            .map(|swatch| swatch.color().to_oklab().b)
            .collect()
    }

    #[test]
    fn test_apply_prefers_salient_color() {
        // Arrange
        let problem = gray_between(0.0, 1.0, 2);

        // Act
        let actual = Strategy::from(Effort::default()).apply(&problem);

        // Assert
        assert_eq!(read_b(&actual), [0.0, 0.1]);
    }

    #[test]
    fn test_apply_skips_similar_color() {
        // Arrange
        let problem = similar_blues();

        // Act
        let actual = Strategy::from(Effort::default()).apply(&problem);

        // Assert
        assert!(!read_b(&actual).contains(&-0.13));
    }

    #[test]
    fn test_apply_ratios_sum_to_one() {
        // Arrange
        let problem = similar_blues();

        // Act
        let actual = Strategy::from(Effort::default()).apply(&problem);

        // Assert
        let total: f64 = actual.iter().map(|swatch| swatch.ratio()).sum();
        assert_abs_diff_eq!(total, 1.0, epsilon = 1e-6);
    }

    #[test]
    fn test_apply_picks_every_candidate_that_fits() {
        // Arrange
        let problem = gray_between(0.0, 1.0, 6);

        // Act
        let actual = Strategy::from(Effort::default()).apply(&problem);

        // Assert
        assert_eq!(actual.len(), 3);
    }

    #[test]
    fn test_apply_counts_ineligible_colors_in_error() {
        // Arrange
        // Light colors under the eligible ratio together cover more than the white.
        let mut scored_swatches = vec![scored_swatch(BLACK, 0.3), scored_swatch(WHITE, 0.2)];
        for index in 0..40 {
            let b = -0.02 + 0.04 * f64::from(index) / 39.0;
            scored_swatches.push(scored_swatch(color(0.95, 0.0, b), 0.005));
        }
        let problem = SelectionProblem::of_swatches(&scored_swatches, 1);

        // Act
        let actual = Strategy::from(Effort::default()).apply(&problem);

        // Assert
        assert_eq!(actual[0].color(), WHITE);
    }

    #[test]
    fn test_apply_zero_count() {
        // Arrange
        let problem = gray_between(0.0, 1.0, 0);

        // Act
        let actual = Strategy::from(Effort::default()).apply(&problem);

        // Assert
        assert!(actual.is_empty());
    }

    #[test]
    fn test_minimize_picks_distinct_points() {
        // Arrange
        let points = points_on_line(&[0.0, 1.0, 2.0, 3.0]);
        let problem = SelectionProblem::of_points(&points, &[1.0; 4], vec![0, 1, 2, 3], 3);
        let hill_climbing = HillClimbing::new(Objective::new(0.05), 10);

        // Act
        let mut actual = hill_climbing.minimize(&problem);

        // Assert
        actual.sort_unstable();
        actual.dedup();
        assert_eq!(actual.len(), 3);
    }

    #[test]
    fn test_minimize_picks_among_candidates() {
        // Arrange: the middle point would cost the least, but it is not a candidate.
        let points = points_on_line(&[0.0, 1.0, 2.0]);
        let problem = SelectionProblem::of_points(&points, &[1.0, 3.0, 2.0], vec![0, 2], 1);

        // Act
        let actual = NO_DIVERSITY.minimize(&problem);

        // Assert: the second candidate, the last point.
        assert_eq!(actual, [1]);
    }

    #[test]
    fn test_minimize_without_random_starts_stays_in_trap() {
        // Arrange
        let problem = greedy_trap();
        let hill_climbing = HillClimbing::new(Objective::new(0.0), 0);

        // Act
        let mut actual = hill_climbing.minimize(&problem);

        // Assert
        actual.sort_unstable();
        assert_eq!(actual, [0, 2, 4]);
    }

    #[test]
    fn test_minimize_with_random_starts_escapes_trap() {
        // Arrange
        let problem = greedy_trap();
        let hill_climbing = HillClimbing::new(Objective::new(0.0), 10);

        // Act
        let mut actual = hill_climbing.minimize(&problem);

        // Assert
        actual.sort_unstable();
        assert_eq!(actual, [1, 3, 4]);
    }

    #[test]
    fn test_pick_randomly_picks_distinct_candidates() {
        // Arrange
        let points = points_on_line(&[0.0, 1.0, 2.0, 3.0]);
        let problem = SelectionProblem::of_points(&points, &[1.0; 4], vec![0, 1, 2, 3], 4);

        // Act
        let mut actual = pick_randomly(&problem, &mut SplitMix64::new(0));

        // Assert
        actual.sort_unstable();
        assert_eq!(actual, [0, 1, 2, 3]);
    }

    #[test]
    fn test_pick_greedily_picks_lowest_cost_first() {
        // Arrange
        let problem = three_on_a_line();

        // Act
        let actual = NO_DIVERSITY.pick_greedily(&problem);

        // Assert
        assert_eq!(actual, [1]);
    }

    #[test]
    fn test_swap_while_improving_repeats_swaps() {
        // Arrange: from both ends, two swaps reach the points nearest to the others.
        let points = points_on_line(&[0.0, 1.0, 2.0, 3.0, 4.0, 5.0]);
        let problem = SelectionProblem::of_points(&points, &[1.0; 6], vec![0, 1, 2, 3, 4, 5], 2);

        // Act
        let actual = NO_DIVERSITY.swap_while_improving(&problem, vec![0, 5]);

        // Assert
        assert_eq!(actual, [1, 4]);
    }

    #[test]
    fn test_swap_while_improving_stops_at_max_swaps() {
        // Arrange
        // The first of the two swaps from both ends moves the first pick.
        let points = points_on_line(&[0.0, 1.0, 2.0, 3.0, 4.0, 5.0]);
        let problem = SelectionProblem::of_points(&points, &[1.0; 6], vec![0, 1, 2, 3, 4, 5], 2);
        let hill_climbing = HillClimbing {
            max_swaps: 1,
            ..NO_DIVERSITY
        };

        // Act
        let actual = hill_climbing.swap_while_improving(&problem, vec![0, 5]);

        // Assert
        assert_eq!(actual, [1, 5]);
    }

    #[test]
    fn test_find_best_swap_lowers_cost() {
        // Arrange
        let problem = three_on_a_line();

        // Act
        let actual = NO_DIVERSITY.find_best_swap(&problem, &[0]);

        // Assert
        let expected = Swap {
            slot: 0,
            candidate: 1,
        };
        assert_eq!(actual, Some(expected));
    }

    #[test]
    fn test_find_best_swap_none_at_lowest_cost() {
        // Arrange
        let problem = three_on_a_line();

        // Act
        let actual = NO_DIVERSITY.find_best_swap(&problem, &[1]);

        // Assert
        assert_eq!(actual, None);
    }

    #[test]
    fn test_find_best_swap_takes_first_on_tie() {
        // Arrange: swapping to either middle point lowers the cost the same.
        let points = points_on_line(&[0.0, 1.0, 2.0, 3.0]);
        let problem = SelectionProblem::of_points(&points, &[1.0; 4], vec![0, 1, 2, 3], 1);

        // Act
        let actual = NO_DIVERSITY.find_best_swap(&problem, &[0]);

        // Assert
        let expected = Swap {
            slot: 0,
            candidate: 1,
        };
        assert_eq!(actual, Some(expected));
    }

    #[test]
    fn test_find_lowest_skips_picked() {
        // Arrange
        let costs = [0.0, 3.0, 2.0, 0.0, 1.0, 4.0];

        // Act
        let actual = find_lowest(&costs, 3, &[0], f64::INFINITY);

        // Assert
        assert_eq!(actual, Some((1, 1)));
    }
}
