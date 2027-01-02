use crate::next::extraction::point::Point;

/// The nearest and the second nearest centers of a point.
#[derive(Debug)]
pub(super) struct Nearest {
    /// The index of the nearest center, the first one on a tie.
    pub(super) center: usize,
    /// The distance to the nearest center.
    pub(super) distance: f64,
    /// The distance to the second nearest center, infinite if there is one center.
    pub(super) second_distance: f64,
}

/// Finds the nearest centers of a point by measuring every center.
///
/// # Arguments
/// * `point` - The point to match.
/// * `centers` - The centers, at least one.
///
/// # Returns
/// The nearest center and the distances to the two nearest centers.
pub(super) fn find_nearest<const N: usize>(point: Point<N>, centers: &[Point<N>]) -> Nearest {
    let mut center = 0;
    let mut nearest_squared = f64::INFINITY;
    let mut second_squared = f64::INFINITY;
    for (index, &other) in centers.iter().enumerate() {
        let distance_squared = point.distance_squared(other);
        if distance_squared < nearest_squared {
            second_squared = nearest_squared;
            nearest_squared = distance_squared;
            center = index;
        } else {
            second_squared = second_squared.min(distance_squared);
        }
    }
    Nearest {
        center,
        distance: nearest_squared.sqrt(),
        second_distance: second_squared.sqrt(),
    }
}

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;

    use super::*;
    use crate::next::testing::{
        color::{BLACK, WHITE, gray},
        extraction::point_from_color,
    };

    #[test]
    fn test_find_nearest() {
        // Arrange
        let centers = [point_from_color(BLACK), point_from_color(WHITE)];

        // Act
        let actual = find_nearest(point_from_color(gray(0.6)), &centers);

        // Assert: 0.4 to white and 0.6 to black.
        assert_eq!(actual.center, 1);
        assert_abs_diff_eq!(actual.distance, 0.4, epsilon = 1e-6);
        assert_abs_diff_eq!(actual.second_distance, 0.6, epsilon = 1e-6);
    }

    #[test]
    fn test_find_nearest_first_on_tie() {
        // Arrange
        let centers = [point_from_color(BLACK), point_from_color(WHITE)];

        // Act
        let actual = find_nearest(point_from_color(gray(0.5)), &centers);

        // Assert
        assert_eq!(actual.center, 0);
        assert_eq!(actual.distance, actual.second_distance);
    }

    #[test]
    fn test_find_nearest_one_center() {
        // Act
        let actual = find_nearest(point_from_color(BLACK), &[point_from_color(WHITE)]);

        // Assert
        assert_eq!(actual.second_distance, f64::INFINITY);
    }
}
