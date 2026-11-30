use super::objective::Objective;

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
    /// * `count` - The number of candidates to pick, at most the number of choices.
    ///
    /// # Returns
    /// The positions of the picked candidates among the choices.
    pub(super) fn minimize(&self, objective: &Objective, count: usize) -> Vec<usize> {
        match self {
            Self::HillClimbing(hill_climbing) => hill_climbing.minimize(objective, count),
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
    /// * `count` - The number of candidates to pick, at most the number of choices.
    ///
    /// # Returns
    /// The positions of the picked candidates among the choices.
    fn minimize(&self, objective: &Objective, count: usize) -> Vec<usize> {
        let picked = self.pick_greedily(objective, count);
        self.swap_while_improving(objective, picked)
    }

    /// Picks choices one by one, each lowering the cost the most.
    ///
    /// # Arguments
    /// * `objective` - The cost to lower.
    /// * `count` - The number of candidates to pick, at most the number of choices.
    ///
    /// # Returns
    /// The positions of the picked candidates among the choices, in the order picked.
    fn pick_greedily(&self, objective: &Objective, count: usize) -> Vec<usize> {
        let mut picked = Vec::with_capacity(count);
        for _ in 0..count {
            // A tie keeps the lowest position.
            let mut best = 0;
            let mut lowest = f64::INFINITY;
            for position in 0..objective.count_choices() {
                if picked.contains(&position) {
                    continue;
                }
                picked.push(position);
                let cost = objective.measure_cost(&picked);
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

    /// Swaps one picked candidate for another choice while a swap lowers the cost.
    ///
    /// # Arguments
    /// * `objective` - The cost to lower.
    /// * `picked` - The positions of the picked candidates among the choices.
    ///
    /// # Returns
    /// The positions after the last swap that lowered the cost.
    fn swap_while_improving(&self, objective: &Objective, mut picked: Vec<usize>) -> Vec<usize> {
        while let Some(swapped) = self.find_best_swap(objective, &picked) {
            picked = swapped;
        }
        picked
    }

    /// Finds the swap of one picked candidate for another choice that lowers the cost the most.
    ///
    /// # Arguments
    /// * `objective` - The cost to lower.
    /// * `picked` - The positions of the picked candidates among the choices.
    ///
    /// # Returns
    /// The positions after the swap, the first one on a tie, or `None` if no swap lowers the cost.
    fn find_best_swap(&self, objective: &Objective, picked: &[usize]) -> Option<Vec<usize>> {
        let mut lowest = objective.measure_cost(picked) - Self::IMPROVEMENT;
        let mut best = None;
        for slot in 0..picked.len() {
            for position in 0..objective.count_choices() {
                if picked.contains(&position) {
                    continue;
                }

                let mut swapped = picked.to_vec();
                swapped[slot] = position;
                let cost = objective.measure_cost(&swapped);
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
    use crate::next::math::Vector;

    /// Creates points on a line.
    fn points_at(xs: &[f64]) -> Vec<Vector<3>> {
        xs.iter().map(|&x| Vector([x, 0.0, 0.0])).collect()
    }

    /// Creates the cost of three points on a line, the middle one nearest to the others.
    fn three_on_a_line() -> Objective<'static> {
        let points = points_at(&[0.0, 1.0, 2.0]);
        Objective::of_candidates(&[1.0; 3], &points, &[0, 1, 2], 0.0)
    }

    #[test]
    fn test_minimize_picks_distinct_candidates() {
        // Arrange
        let points = points_at(&[0.0, 1.0, 2.0, 3.0]);
        let objective = Objective::of_candidates(&[1.0; 4], &points, &[0, 1, 2, 3], 0.1);

        // Act
        let mut actual = Search::default().minimize(&objective, 3);

        // Assert
        actual.sort_unstable();
        actual.dedup();
        assert_eq!(actual.len(), 3);
    }

    #[test]
    fn test_pick_greedily_picks_lowest_cost_first() {
        // Arrange
        let objective = three_on_a_line();

        // Act
        let actual = HillClimbing.pick_greedily(&objective, 1);

        // Assert
        assert_eq!(actual, [1]);
    }

    #[test]
    fn test_swap_while_improving_repeats_swaps() {
        // Arrange: from both ends, two swaps reach the points nearest to the others.
        let points = points_at(&[0.0, 1.0, 2.0, 3.0, 4.0, 5.0]);
        let objective = Objective::of_candidates(&[1.0; 6], &points, &[0, 1, 2, 3, 4, 5], 0.0);

        // Act
        let actual = HillClimbing.swap_while_improving(&objective, vec![0, 5]);

        // Assert
        assert_eq!(actual, [1, 4]);
    }

    #[test]
    fn test_find_best_swap_lowers_cost() {
        // Arrange
        let objective = three_on_a_line();

        // Act
        let actual = HillClimbing.find_best_swap(&objective, &[0]);

        // Assert
        assert_eq!(actual, Some(vec![1]));
    }

    #[test]
    fn test_find_best_swap_none_at_lowest_cost() {
        // Arrange
        let objective = three_on_a_line();

        // Act
        let actual = HillClimbing.find_best_swap(&objective, &[1]);

        // Assert
        assert_eq!(actual, None);
    }

    #[test]
    fn test_find_best_swap_takes_first_on_tie() {
        // Arrange: swapping to either middle point lowers the cost the same.
        let points = points_at(&[0.0, 1.0, 2.0, 3.0]);
        let objective = Objective::of_candidates(&[1.0; 4], &points, &[0, 1, 2, 3], 0.0);

        // Act
        let actual = HillClimbing.find_best_swap(&objective, &[0]);

        // Assert
        assert_eq!(actual, Some(vec![1]));
    }
}
