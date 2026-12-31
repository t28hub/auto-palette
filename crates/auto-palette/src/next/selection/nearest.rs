/// The two picks nearest to a color.
#[derive(Debug, PartialEq)]
pub(super) struct Nearest {
    /// The place of the nearest pick among the picks, not its candidate index, the first on a tie.
    pub(super) slot: usize,
    /// The distance to the nearest pick.
    pub(super) distance: f64,
    /// The distance to the second nearest pick, infinite if there is one pick.
    pub(super) second_distance: f64,
}

impl Nearest {
    /// Finds the two picks nearest to a color.
    ///
    /// # Arguments
    /// * `distances` - The distance from the color to each pick, at least one.
    ///
    /// # Returns
    /// The nearest pick and the distances to the two nearest picks.
    pub(super) fn find(distances: impl Iterator<Item = f64>) -> Self {
        let mut nearest = Self {
            slot: 0,
            distance: f64::INFINITY,
            second_distance: f64::INFINITY,
        };
        for (slot, distance) in distances.enumerate() {
            if distance < nearest.distance {
                nearest.second_distance = nearest.distance;
                nearest.distance = distance;
                nearest.slot = slot;
            } else if distance < nearest.second_distance {
                nearest.second_distance = distance;
            }
        }
        nearest
    }

    /// Returns the distance to the nearest pick other than one.
    ///
    /// # Arguments
    /// * `slot` - The place among the picks of the one to leave out.
    ///
    /// # Returns
    /// The distance, infinite if there is no other pick.
    pub(super) fn distance_without(&self, slot: usize) -> f64 {
        if self.slot == slot {
            self.second_distance
        } else {
            self.distance
        }
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::one_pick(&[2.0], 0, 2.0, f64::INFINITY)]
    #[case::nearest_first(&[1.0, 3.0, 2.0], 0, 1.0, 2.0)]
    #[case::nearest_last(&[3.0, 2.0, 1.0], 2, 1.0, 2.0)]
    #[case::tie(&[2.0, 1.0, 1.0], 1, 1.0, 1.0)]
    fn test_find(
        #[case] distances: &[f64],
        #[case] slot: usize,
        #[case] distance: f64,
        #[case] second_distance: f64,
    ) {
        // Act
        let actual = Nearest::find(distances.iter().copied());

        // Assert
        let expected = Nearest {
            slot,
            distance,
            second_distance,
        };
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case::nearest(1, 2.0)]
    #[case::other(0, 1.0)]
    fn test_distance_without(#[case] slot: usize, #[case] expected: f64) {
        // Arrange
        let nearest = Nearest {
            slot: 1,
            distance: 1.0,
            second_distance: 2.0,
        };

        // Act
        let actual = nearest.distance_without(slot);

        // Assert
        assert_eq!(actual, expected);
    }
}
