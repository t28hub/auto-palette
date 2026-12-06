use crate::next::math::{DistanceMetric, Vector};

/// The cost of picking some of the colors, lower for a better palette.
#[derive(Debug)]
pub(super) struct Objective<'a> {
    /// The importance of each color, summing to 1.0.
    importances: Vec<f64>,
    /// The distance from each color to each choice.
    distances: Vec<Vec<f64>>,
    /// The indices of the colors that can be picked.
    choices: &'a [usize],
    /// How much the spread of the picked colors counts against their error.
    diversity: f64,
}

impl<'a> Objective<'a> {
    /// Creates the cost of picking among some colors, with the error over every color.
    ///
    /// # Arguments
    /// * `importances` - The importance of each color.
    /// * `points` - The embedded coordinates of each color, in the same order.
    /// * `choices` - The indices of the colors that can be picked, at least one.
    /// * `diversity` - How much the spread of the picked colors counts against their error.
    ///
    /// # Returns
    /// The cost of picking among `choices`.
    pub(super) fn of_colors(
        importances: &[f64],
        points: &[Vector<3>],
        choices: &'a [usize],
        diversity: f64,
    ) -> Self {
        let total: f64 = importances.iter().sum();
        let shares = importances
            .iter()
            .map(|importance| importance / total)
            .collect();
        let distances = points
            .iter()
            .map(|&point| {
                choices
                    .iter()
                    .map(|&index| DistanceMetric::Euclidean.distance(point, points[index]))
                    .collect()
            })
            .collect();
        Self {
            importances: shares,
            distances,
            choices,
            diversity,
        }
    }

    /// Counts the colors that can be picked.
    ///
    /// # Returns
    /// The number of choices.
    pub(super) fn count_choices(&self) -> usize {
        self.choices.len()
    }

    /// Measures the cost of some picked colors.
    ///
    /// # Arguments
    /// * `picked` - The positions of the picked colors among the choices, at least one.
    ///
    /// # Returns
    /// The recoloring error of every color weighted by importance, minus the diversity times
    /// the mean distance from each picked color to its nearest other.
    pub(super) fn measure_cost(&self, picked: &[usize]) -> f64 {
        // Each color is drawn with its nearest picked color.
        let error: f64 = self
            .importances
            .iter()
            .zip(&self.distances)
            .map(|(importance, row)| importance * find_nearest_distance(row, picked.iter()))
            .sum();
        if picked.len() < 2 {
            return error;
        }
        let spread: f64 = picked
            .iter()
            .map(|&position| {
                let color = self.choices[position];
                let row = &self.distances[color];
                let others = picked.iter().filter(|&&other| other != position);
                find_nearest_distance(row, others)
            })
            .sum();
        error - self.diversity * spread / picked.len() as f64
    }
}

/// Finds the smallest distance in a row of distances to the choices.
///
/// # Arguments
/// * `row` - The distance from one color to each choice.
/// * `positions` - The positions of some choices.
///
/// # Returns
/// The smallest distance to those colors, infinite if there are none.
fn find_nearest_distance<'a>(row: &[f64], positions: impl Iterator<Item = &'a usize>) -> f64 {
    let mut nearest = f64::INFINITY;
    for &position in positions {
        nearest = nearest.min(row[position]);
    }
    nearest
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assert_approx_eq;

    /// Creates points on a line.
    fn points_at(xs: &[f64]) -> Vec<Vector<3>> {
        xs.iter().map(|&x| Vector([x, 0.0, 0.0])).collect()
    }

    #[test]
    fn test_measure_cost_weights_error_by_importance() {
        // Arrange
        let points = points_at(&[0.0, 1.0]);
        let objective = Objective::of_colors(&[3.0, 1.0], &points, &[0, 1], 0.0);

        // Act
        let actual = objective.measure_cost(&[0]);

        // Assert: a quarter of the importance is 1.0 away.
        assert_approx_eq!(actual, 0.25);
    }

    #[test]
    fn test_measure_cost_counts_every_color() {
        // Arrange
        let points = points_at(&[0.0, 1.0, 1.0]);
        let objective = Objective::of_colors(&[2.0, 1.0, 1.0], &points, &[0, 1], 0.0);

        // Act
        let actual = objective.measure_cost(&[0]);

        // Assert
        assert_approx_eq!(actual, 0.5);
    }

    #[test]
    fn test_measure_cost_subtracts_diversity() {
        // Arrange
        let points = points_at(&[0.0, 1.0]);
        let objective = Objective::of_colors(&[1.0, 1.0], &points, &[0, 1], 0.5);

        // Act
        let actual = objective.measure_cost(&[0, 1]);

        // Assert: no error, and each pick is 1.0 from the other.
        assert_approx_eq!(actual, -0.5);
    }
}
