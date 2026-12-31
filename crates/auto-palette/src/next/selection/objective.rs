use super::problem::SelectionProblem;

/// A cost of picked colors, lower for a better palette.
#[derive(Debug, Clone, Copy)]
pub(super) enum Objective {
    /// The recoloring error minus the diversity ([`LinHanrahan`]).
    LinHanrahan(LinHanrahan),
}

impl Default for Objective {
    fn default() -> Self {
        Self::LinHanrahan(LinHanrahan::default())
    }
}

impl Objective {
    /// Evaluates the cost of some picked swatches.
    ///
    /// # Arguments
    /// * `problem` - The swatches to pick among.
    /// * `picked` - The picked candidates, as indices into the candidates, at least one.
    ///
    /// # Returns
    /// The cost of `picked`, lower for a better palette.
    pub(super) fn evaluate(&self, problem: &SelectionProblem, picked: &[usize]) -> f64 {
        match self {
            Self::LinHanrahan(lin_hanrahan) => lin_hanrahan.evaluate(problem, picked),
        }
    }
}

/// The recoloring error weighted by importance minus the diversity of the picked colors.
///
/// These are the two features that best predicted the color themes people picked in ["Modeling
/// How People Extract Color Themes from Images"][paper] (Lin and Hanrahan, CHI 2013). Each pick's
/// part of the diversity is weighted by how well it meets the mood, so the lean toward the mood
/// scales with the distances between the colors.
///
/// [paper]: http://vis.stanford.edu/files/2013-ColorThemes-CHI.pdf
#[derive(Debug, Clone, Copy)]
pub(super) struct LinHanrahan {
    /// The coefficient of the diversity for each swatch after the first.
    diversity_coefficient: f64,
}

impl Default for LinHanrahan {
    fn default() -> Self {
        Self::new(Self::DIVERSITY_COEFFICIENT)
    }
}

impl LinHanrahan {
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
    fn evaluate(&self, problem: &SelectionProblem, picked: &[usize]) -> f64 {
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
        let coefficient = self.diversity_coefficient * (problem.count() - 1) as f64;
        error - coefficient * spread / picked.len() as f64
    }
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
    use approx::assert_abs_diff_eq;

    use super::*;
    use crate::next::{
        swatch::ScoredSwatch,
        testing::{
            color::{BLACK, WHITE},
            palette::{points_on_line, scored_swatch},
        },
    };

    #[test]
    fn test_evaluate_weights_error_by_importance() {
        // Arrange
        let points = points_on_line(&[0.0, 1.0]);
        let problem = SelectionProblem::of_points(&points, &[3.0, 1.0], vec![0, 1], 1);

        // Act
        let actual = LinHanrahan::new(0.0).evaluate(&problem, &[0]);

        // Assert: a quarter of the importance is 1.0 away.
        assert_abs_diff_eq!(actual, 0.25, epsilon = 1e-6);
    }

    #[test]
    fn test_evaluate_counts_every_point() {
        // Arrange
        let points = points_on_line(&[0.0, 1.0, 1.0]);
        let problem = SelectionProblem::of_points(&points, &[2.0, 1.0, 1.0], vec![0, 1], 1);

        // Act
        let actual = LinHanrahan::new(0.0).evaluate(&problem, &[0]);

        // Assert
        assert_abs_diff_eq!(actual, 0.5, epsilon = 1e-6);
    }

    #[test]
    fn test_evaluate_subtracts_diversity() {
        // Arrange
        let points = points_on_line(&[0.0, 1.0]);
        let problem = SelectionProblem::of_points(&points, &[1.0, 1.0], vec![0, 1], 2);

        // Act
        let actual = LinHanrahan::new(0.5).evaluate(&problem, &[0, 1]);

        // Assert: no error, and each pick is 1.0 from the other.
        assert_abs_diff_eq!(actual, -0.5, epsilon = 1e-6);
    }

    #[test]
    fn test_evaluate_scales_diversity_by_count() {
        // Arrange: picking 3 points counts the diversity twice.
        let points = points_on_line(&[0.0, 1.0, 2.0]);
        let problem = SelectionProblem::of_points(&points, &[0.0, 1.0, 1.0], vec![0, 1, 2], 3);

        // Act
        let actual = LinHanrahan::new(0.5).evaluate(&problem, &[1, 2]);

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
        let actual = LinHanrahan::new(1.0).evaluate(&problem, &[0, 1]);

        // Assert
        // No error, and the picks 1.0 apart count fully and by half.
        assert_abs_diff_eq!(actual, -0.75, epsilon = 1e-6);
    }
}
