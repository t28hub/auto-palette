use crate::next::math::{DistanceMetric, Vector};

/// The points to pick among and how many to pick.
#[derive(Debug)]
pub(super) struct SelectionProblem {
    /// The importance of each point, adding up to 1.0.
    weights: Vec<f64>,
    /// The distance from each point to each candidate.
    distances: Vec<Vec<f64>>,
    /// The indices of the points that can be picked.
    candidates: Vec<usize>,
    /// The number of points to pick.
    count: usize,
}

impl SelectionProblem {
    /// Creates the problem of picking `count` of some points.
    ///
    /// # Arguments
    /// * `points` - The coordinates of each point.
    /// * `importances` - The importance of each point, in the same order.
    /// * `candidates` - The indices of the points that can be picked, at least one.
    /// * `count` - The number of points to pick, from 1 to the number of candidates.
    ///
    /// # Returns
    /// The problem of picking `count` points among `candidates`.
    pub(super) fn of_points(
        points: &[Vector<3>],
        importances: &[f64],
        candidates: Vec<usize>,
        count: usize,
    ) -> Self {
        debug_assert!((1..=candidates.len()).contains(&count));
        let total: f64 = importances.iter().sum();
        let weights = importances
            .iter()
            .map(|importance| importance / total)
            .collect();
        let distances = points
            .iter()
            .map(|&point| {
                candidates
                    .iter()
                    .map(|&index| {
                        let other = points[index];
                        point.distance(other, DistanceMetric::Euclidean)
                    })
                    .collect()
            })
            .collect();
        Self {
            weights,
            distances,
            candidates,
            count,
        }
    }

    /// Returns the importance of each point.
    ///
    /// # Returns
    /// The weights, adding up to 1.0.
    #[inline]
    pub(super) fn weights(&self) -> &[f64] {
        &self.weights
    }

    /// Returns the distance from each point to each candidate.
    ///
    /// # Returns
    /// A row for each point, with a distance for each candidate.
    #[inline]
    pub(super) fn distances(&self) -> &[Vec<f64>] {
        &self.distances
    }

    /// Returns the point of a candidate.
    ///
    /// # Arguments
    /// * `position` - The position of the candidate.
    ///
    /// # Returns
    /// The index of the point.
    #[inline]
    pub(super) fn candidate(&self, position: usize) -> usize {
        self.candidates[position]
    }

    /// Counts the points that can be picked.
    ///
    /// # Returns
    /// The number of candidates.
    #[inline]
    pub(super) fn count_candidates(&self) -> usize {
        self.candidates.len()
    }

    /// Returns the number of points to pick.
    ///
    /// # Returns
    /// The count, from 1 to the number of candidates.
    #[inline]
    pub(super) const fn count(&self) -> usize {
        self.count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Creates points on a line.
    fn points_at(xs: &[f64]) -> Vec<Vector<3>> {
        xs.iter().map(|&x| Vector([x, 0.0, 0.0])).collect()
    }

    #[test]
    fn test_of_points_scales_weights() {
        // Act
        let actual = SelectionProblem::of_points(&points_at(&[0.0, 1.0]), &[3.0, 1.0], vec![0], 1);

        // Assert
        assert_eq!(actual.weights(), [0.75, 0.25]);
    }

    #[test]
    fn test_of_points_measures_distances_to_candidates() {
        // Arrange
        let points = points_at(&[0.0, 1.0, 3.0]);

        // Act
        let actual = SelectionProblem::of_points(&points, &[1.0; 3], vec![0, 2], 1);

        // Assert
        assert_eq!(actual.distances(), [[0.0, 3.0], [1.0, 2.0], [3.0, 0.0]]);
    }

    #[test]
    fn test_candidate() {
        // Arrange
        let problem =
            SelectionProblem::of_points(&points_at(&[0.0, 1.0, 3.0]), &[1.0; 3], vec![0, 2], 1);

        // Act
        let actual = problem.candidate(1);

        // Assert
        assert_eq!(actual, 2);
    }
}
