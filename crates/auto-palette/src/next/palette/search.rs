use super::{objective::Objective, problem::SelectionProblem};

/// A method that finds the picks with the lowest cost.
#[derive(Debug, Clone, Copy)]
pub(super) enum Search {
    /// Greedy picks, then swaps while the cost drops ([`HillClimbing`]).
    HillClimbing(HillClimbing),
}

impl Default for Search {
    fn default() -> Self {
        Self::HillClimbing(HillClimbing)
    }
}

impl Search {
    /// Finds the picks with the lowest cost.
    ///
    /// # Arguments
    /// * `objective` - The cost to lower.
    /// * `problem` - The points to pick among.
    ///
    /// # Returns
    /// The positions of the picked points among the candidates.
    pub(super) fn minimize(&self, objective: &Objective, problem: &SelectionProblem) -> Vec<usize> {
        match self {
            Self::HillClimbing(hill_climbing) => hill_climbing.minimize(objective, problem),
        }
    }
}

/// Greedy picks, then swaps one pick at a time while the cost drops, as in Lin and Hanrahan.
#[derive(Debug, Clone, Copy)]
pub(super) struct HillClimbing;

impl HillClimbing {
    /// The smallest drop in cost that a swap must make, so that hill climbing stops.
    const IMPROVEMENT: f64 = 1e-12;

    /// Finds picks with a low cost, starting from greedy picks.
    ///
    /// # Arguments
    /// * `objective` - The cost to lower.
    /// * `problem` - The points to pick among.
    ///
    /// # Returns
    /// The positions of the picked points among the candidates.
    fn minimize(&self, objective: &Objective, problem: &SelectionProblem) -> Vec<usize> {
        let picked = self.pick_greedily(objective, problem);
        self.swap_while_improving(objective, problem, picked)
    }

    /// Picks candidates one by one, each lowering the cost the most.
    ///
    /// # Arguments
    /// * `objective` - The cost to lower.
    /// * `problem` - The points to pick among.
    ///
    /// # Returns
    /// The positions of the picked points among the candidates, in the order picked.
    fn pick_greedily(&self, objective: &Objective, problem: &SelectionProblem) -> Vec<usize> {
        let count = problem.count();
        let mut picked = Vec::with_capacity(count);
        for _ in 0..count {
            // A tie keeps the lowest position.
            let mut best = 0;
            let mut lowest = f64::INFINITY;
            for position in 0..problem.candidates().len() {
                if picked.contains(&position) {
                    continue;
                }
                picked.push(position);
                let cost = objective.evaluate(problem, &picked);
                picked.pop();
                if cost < lowest {
                    lowest = cost;
                    best = position;
                }
            }
            picked.push(best);
        }
        picked
    }

    /// Swaps one picked point for another candidate while a swap lowers the cost.
    ///
    /// # Arguments
    /// * `objective` - The cost to lower.
    /// * `problem` - The points to pick among.
    /// * `picked` - The positions of the picked points among the candidates.
    ///
    /// # Returns
    /// The positions after the last swap that lowered the cost.
    fn swap_while_improving(
        &self,
        objective: &Objective,
        problem: &SelectionProblem,
        mut picked: Vec<usize>,
    ) -> Vec<usize> {
        while let Some(swapped) = self.find_best_swap(objective, problem, &picked) {
            picked = swapped;
        }
        picked
    }

    /// Finds the swap of one picked point for another candidate that lowers the cost the most.
    ///
    /// # Arguments
    /// * `objective` - The cost to lower.
    /// * `problem` - The points to pick among.
    /// * `picked` - The positions of the picked points among the candidates.
    ///
    /// # Returns
    /// The positions after the swap, the first one on a tie, or `None` if no swap lowers the cost.
    fn find_best_swap(
        &self,
        objective: &Objective,
        problem: &SelectionProblem,
        picked: &[usize],
    ) -> Option<Vec<usize>> {
        let mut lowest = objective.evaluate(problem, picked) - Self::IMPROVEMENT;
        let mut best = None;
        for slot in 0..picked.len() {
            for position in 0..problem.candidates().len() {
                if picked.contains(&position) {
                    continue;
                }

                let mut swapped = picked.to_vec();
                swapped[slot] = position;
                let cost = objective.evaluate(problem, &swapped);
                if cost < lowest {
                    lowest = cost;
                    best = Some(swapped);
                }
            }
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::next::{math::Vector, palette::objective::LinHanrahan};

    /// Creates points on a line.
    fn points_at(xs: &[f64]) -> Vec<Vector<3>> {
        xs.iter().map(|&x| Vector([x, 0.0, 0.0])).collect()
    }

    /// Creates the problem of picking one of three points on a line.
    ///
    /// The middle point is the nearest to the others.
    fn three_on_a_line() -> SelectionProblem {
        let points = points_at(&[0.0, 1.0, 2.0]);
        SelectionProblem::of_points(&points, &[1.0; 3], vec![0, 1, 2], 1)
    }

    /// The objective without diversity, so the cost is the recoloring error alone.
    const NO_DIVERSITY: Objective = Objective::LinHanrahan(LinHanrahan::new(0.0));

    #[test]
    fn test_minimize_picks_distinct_points() {
        // Arrange
        let points = points_at(&[0.0, 1.0, 2.0, 3.0]);
        let problem = SelectionProblem::of_points(&points, &[1.0; 4], vec![0, 1, 2, 3], 3);
        let objective = Objective::LinHanrahan(LinHanrahan::new(0.05));

        // Act
        let mut actual = Search::default().minimize(&objective, &problem);

        // Assert
        actual.sort_unstable();
        actual.dedup();
        assert_eq!(actual.len(), 3);
    }

    #[test]
    fn test_minimize_picks_among_candidates() {
        // Arrange: the middle point would cost the least, but it is not a candidate.
        let points = points_at(&[0.0, 1.0, 2.0]);
        let problem = SelectionProblem::of_points(&points, &[1.0, 3.0, 2.0], vec![0, 2], 1);

        // Act
        let actual = Search::default().minimize(&NO_DIVERSITY, &problem);

        // Assert: the second candidate, the last point.
        assert_eq!(actual, [1]);
    }

    #[test]
    fn test_pick_greedily_picks_lowest_cost_first() {
        // Arrange
        let problem = three_on_a_line();

        // Act
        let actual = HillClimbing.pick_greedily(&NO_DIVERSITY, &problem);

        // Assert
        assert_eq!(actual, [1]);
    }

    #[test]
    fn test_swap_while_improving_repeats_swaps() {
        // Arrange: from both ends, two swaps reach the points nearest to the others.
        let points = points_at(&[0.0, 1.0, 2.0, 3.0, 4.0, 5.0]);
        let problem = SelectionProblem::of_points(&points, &[1.0; 6], vec![0, 1, 2, 3, 4, 5], 2);

        // Act
        let actual = HillClimbing.swap_while_improving(&NO_DIVERSITY, &problem, vec![0, 5]);

        // Assert
        assert_eq!(actual, [1, 4]);
    }

    #[test]
    fn test_find_best_swap_lowers_cost() {
        // Arrange
        let problem = three_on_a_line();

        // Act
        let actual = HillClimbing.find_best_swap(&NO_DIVERSITY, &problem, &[0]);

        // Assert
        assert_eq!(actual, Some(vec![1]));
    }

    #[test]
    fn test_find_best_swap_none_at_lowest_cost() {
        // Arrange
        let problem = three_on_a_line();

        // Act
        let actual = HillClimbing.find_best_swap(&NO_DIVERSITY, &problem, &[1]);

        // Assert
        assert_eq!(actual, None);
    }

    #[test]
    fn test_find_best_swap_takes_first_on_tie() {
        // Arrange: swapping to either middle point lowers the cost the same.
        let points = points_at(&[0.0, 1.0, 2.0, 3.0]);
        let problem = SelectionProblem::of_points(&points, &[1.0; 4], vec![0, 1, 2, 3], 1);

        // Act
        let actual = HillClimbing.find_best_swap(&NO_DIVERSITY, &problem, &[0]);

        // Assert
        assert_eq!(actual, Some(vec![1]));
    }
}
