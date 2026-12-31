use std::num::NonZeroU32;

use super::{assignment::Assignment, hamerly::Hamerly};
use crate::next::{
    extraction::{centroid::Centroid, point::Point},
    math::DistanceMetric,
};

/// Lloyd's algorithm, which moves each center to the mean of its points until the centers settle.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Lloyd {
    /// The largest number of iterations.
    max_iterations: NonZeroU32,
    /// The squared distance at or below which a moving center counts as settled.
    tolerance: f64,
}

impl Lloyd {
    /// The default for `max_iterations`.
    const DEFAULT_MAX_ITERATIONS: NonZeroU32 = NonZeroU32::new(50).unwrap();

    /// The default for `tolerance`.
    const DEFAULT_TOLERANCE: f64 = 1e-5;

    /// Creates Lloyd's algorithm with the given options.
    ///
    /// # Arguments
    /// * `max_iterations` - The largest number of iterations.
    /// * `tolerance` - The squared distance at or below which a moving center counts as settled.
    ///
    /// # Returns
    /// Lloyd's algorithm, or `None` if `tolerance` is negative or not finite.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "called by the builder, which is not implemented yet"
        )
    )]
    pub(crate) fn new(max_iterations: NonZeroU32, tolerance: f64) -> Option<Self> {
        if !tolerance.is_finite() || tolerance < 0.0 {
            return None;
        }
        Some(Self {
            max_iterations,
            tolerance,
        })
    }

    /// Scales the tolerance for points scaled by `factor`.
    ///
    /// # Arguments
    /// * `factor` - The factor for the points, finite and not negative.
    ///
    /// # Returns
    /// Lloyd's algorithm with the same `max_iterations`, and the tolerance times `factor` squared.
    #[inline]
    pub(crate) fn scale_tolerance(self, factor: f64) -> Self {
        Self {
            // Multiplies twice, as `factor * factor` alone can underflow.
            tolerance: self.tolerance * factor * factor,
            ..self
        }
    }

    /// Moves each center to the mean of its points until the centers settle.
    ///
    /// # Arguments
    /// * `points` - The points to cluster.
    /// * `centers` - The initial centers, at least one, moved in place.
    ///
    /// # Returns
    /// The center of each point.
    pub(super) fn move_centers<const N: usize>(
        &self,
        points: &[Point<N>],
        centers: &mut [Point<N>],
    ) -> Vec<usize> {
        self.move_centers_with::<Hamerly, N>(points, centers)
    }

    /// Moves the centers like [`Self::move_centers`], finding the nearest centers with `A`.
    ///
    /// # Arguments
    /// * `points` - The points to cluster.
    /// * `centers` - The initial centers, at least one, moved in place.
    ///
    /// # Returns
    /// The center of each point.
    fn move_centers_with<A: Assignment<N>, const N: usize>(
        &self,
        points: &[Point<N>],
        centers: &mut [Point<N>],
    ) -> Vec<usize> {
        let mut assignment = A::new(points, centers);
        let mut assigned = vec![0; points.len()];
        let mut moves = vec![0.0; centers.len()];
        for _ in 0..self.max_iterations.get() {
            let centroids = assignment.assign(points, centers, &moves, &mut assigned);
            moves = update(centers, &centroids);
            let shift = moves.iter().copied().fold(0.0, f64::max);
            if shift.powi(2) <= self.tolerance {
                break;
            }
        }
        assigned
    }
}

impl Default for Lloyd {
    fn default() -> Self {
        Self {
            max_iterations: Self::DEFAULT_MAX_ITERATIONS,
            tolerance: Self::DEFAULT_TOLERANCE,
        }
    }
}

/// Moves each center to its centroid.
///
/// # Arguments
/// * `centers` - The centers to move. A center with no points assigned stays where it is.
/// * `centroids` - The centroid of the points assigned to each center.
///
/// # Returns
/// How far each center moved.
fn update<const N: usize>(centers: &mut [Point<N>], centroids: &[Centroid<N>]) -> Vec<f64> {
    let mut moves = vec![0.0; centers.len()];
    for ((center, centroid), moved) in centers.iter_mut().zip(centroids).zip(&mut moves) {
        let Some(mean) = centroid.point() else {
            continue;
        };
        *moved = center.distance(mean, DistanceMetric::Euclidean);
        *center = mean;
    }
    moves
}

#[cfg(test)]
mod tests {
    use std::array;

    use proptest::{array::uniform5, collection::vec, prelude::*, sample::select};
    use rstest::rstest;

    use super::*;
    use crate::next::{
        extraction::clustering::{naive::Naive, random::SplitMix64},
        math::Vector,
        testing::{
            color::{BLACK, WHITE, gray},
            extraction::{point, point_from_color},
        },
    };

    #[rstest]
    #[case::zero(0.0)]
    #[case::positive(1e-6)]
    fn test_new_accepts_tolerance(#[case] tolerance: f64) {
        // Act
        let actual = Lloyd::new(Lloyd::DEFAULT_MAX_ITERATIONS, tolerance);

        // Assert
        assert!(actual.is_some());
    }

    #[rstest]
    #[case::negative(-1e-6)]
    #[case::nan(f64::NAN)]
    #[case::infinity(f64::INFINITY)]
    fn test_new_rejects_tolerance(#[case] tolerance: f64) {
        // Act
        let actual = Lloyd::new(Lloyd::DEFAULT_MAX_ITERATIONS, tolerance);

        // Assert
        assert!(actual.is_none());
    }

    #[rstest]
    #[case::half(0.5, 0.5, 0.125)]
    #[case::tiny(2f64.powi(1000), 2f64.powi(-540), 2f64.powi(-80))]
    fn test_scale_tolerance(#[case] tolerance: f64, #[case] factor: f64, #[case] expected: f64) {
        // Arrange
        let lloyd = Lloyd::new(Lloyd::DEFAULT_MAX_ITERATIONS, tolerance).unwrap();

        // Act
        let actual = lloyd.scale_tolerance(factor);

        // Assert
        assert_eq!(
            (actual.max_iterations, actual.tolerance),
            (Lloyd::DEFAULT_MAX_ITERATIONS, expected)
        );
    }

    /// Clusters points with `A` and returns the center of each point and where the centers end up.
    fn cluster<A: Assignment<5>>(
        lloyd: Lloyd,
        points: &[Point<5>],
        initial: &[Point<5>],
    ) -> (Vec<usize>, Vec<Vector<5>>) {
        let mut centers = initial.to_vec();
        let assigned = lloyd.move_centers_with::<A, 5>(points, &mut centers);
        let coordinates = centers.into_iter().map(Point::vector).collect();
        (assigned, coordinates)
    }

    #[test]
    fn test_move_centers_hamerly_matches_naive() {
        // Arrange
        // Random points, so that many sit near the border of two centers.
        let mut random = SplitMix64::new(0);
        let points: Vec<Point<5>> = (0..256)
            .map(|_| point(array::from_fn(|_| random.next_f64()), 1.0))
            .collect();
        let initial = &points[..8];
        let expected = cluster::<Naive>(Lloyd::default(), &points, initial);

        // Act
        let actual = cluster::<Hamerly>(Lloyd::default(), &points, initial);

        // Assert
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_move_centers_hamerly_matches_naive_on_tie() {
        // Arrange
        // After the first move, gray 0.25 is as near the center at 0.0 as the one at 0.5.
        let points = [0.0, 0.25, 0.75].map(gray).map(point_from_color);
        let initial = &points[..2];
        let lloyd = Lloyd {
            tolerance: 0.0,
            ..Lloyd::default()
        };
        let expected = cluster::<Naive>(lloyd, &points, initial);

        // Act
        let actual = cluster::<Hamerly>(lloyd, &points, initial);

        // Assert
        assert_eq!(actual, expected);
    }

    /// Generates points, some of them weightless.
    fn any_points() -> impl Strategy<Value = Vec<Point<5>>> {
        // Not on a grid: on a tie between two means, roundoff decides which center is nearer.
        let any_point = (uniform5(0.0..=1.0), select(vec![0.0, 0.5, 1.0]))
            .prop_map(|(coordinates, weight)| point(coordinates, weight));
        vec(any_point, 1..=64)
    }

    proptest! {
        #[test]
        fn test_move_centers_hamerly_matches_naive_on_any_points(
            points in any_points(),
            center_count in 1..=8usize,
        ) {
            // Arrange
            let initial = &points[..center_count.min(points.len())];
            let expected = cluster::<Naive>(Lloyd::default(), &points, initial);

            // Act
            let actual = cluster::<Hamerly>(Lloyd::default(), &points, initial);

            // Assert
            prop_assert_eq!(actual, expected);
        }
    }

    #[test]
    fn test_move_centers_stops_when_centers_settle() {
        // Arrange: any move counts as settled, so gray 0.2 stays with the center at 0.3.
        let points = [0.0, 0.2, 1.0].map(gray).map(point_from_color);
        let mut centers = [0.0, 0.3].map(gray).map(point_from_color);
        let lloyd = Lloyd {
            tolerance: f64::MAX,
            ..Lloyd::default()
        };

        // Act
        let actual = lloyd.move_centers_with::<Naive, 5>(&points, &mut centers);

        // Assert
        assert_eq!(actual, [0, 1, 1]);
    }

    #[test]
    fn test_move_centers_stops_at_max_iterations() {
        // Arrange: one iteration leaves gray 0.2 with the center at 0.3.
        let points = [0.0, 0.2, 1.0].map(gray).map(point_from_color);
        let mut centers = [0.0, 0.3].map(gray).map(point_from_color);
        let lloyd = Lloyd {
            max_iterations: NonZeroU32::MIN,
            tolerance: 0.0,
        };

        // Act
        let actual = lloyd.move_centers_with::<Naive, 5>(&points, &mut centers);

        // Assert
        assert_eq!(actual, [0, 1, 1]);
    }

    #[test]
    fn test_move_centers_repeats_until_centers_settle() {
        // Arrange: gray 0.2 moves to the center at 0.0 once the other center moves to 0.6.
        let points = [0.0, 0.2, 1.0].map(gray).map(point_from_color);
        let mut centers = [0.0, 0.3].map(gray).map(point_from_color);
        let lloyd = Lloyd {
            tolerance: 0.0,
            ..Lloyd::default()
        };

        // Act
        let actual = lloyd.move_centers_with::<Naive, 5>(&points, &mut centers);

        // Assert
        assert_eq!(actual, [0, 0, 1]);
    }

    #[test]
    fn test_update_moves_center_to_mean() {
        // Arrange
        let mut centers = [point_from_color(BLACK)];
        let mut centroid = Centroid::default();
        centroid.add(point_from_color(WHITE));

        // Act
        update(&mut centers, &[centroid]);

        // Assert
        let [lightness, ..] = centers[0].vector().0;
        assert_eq!(lightness, 1.0);
    }

    #[test]
    fn test_update_keeps_center_without_points() {
        // Arrange
        let mut centers = [point_from_color(BLACK)];

        // Act
        update(&mut centers, &[Centroid::default()]);

        // Assert
        let [lightness, ..] = centers[0].vector().0;
        assert_eq!(lightness, 0.0);
    }

    #[test]
    fn test_update_returns_moves() {
        // Arrange: the first center moves by 0.5 in lightness, and the second has no points.
        let mut centers = [point_from_color(BLACK), point_from_color(BLACK)];
        let mut centroid = Centroid::default();
        centroid.add(point_from_color(gray(0.5)));

        // Act
        let actual = update(&mut centers, &[centroid, Centroid::default()]);

        // Assert
        assert_eq!(actual, [0.5, 0.0]);
    }
}
