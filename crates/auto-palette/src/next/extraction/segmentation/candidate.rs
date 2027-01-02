use std::cmp::Ordering;

use super::SegmentId;

/// A pixel waiting to join a segment, the closest first in a heap.
#[derive(Debug, Clone, Copy)]
pub(super) struct Candidate {
    /// The index of the pixel, row by row.
    pub(super) index: u32,
    /// The segment to join.
    pub(super) segment: SegmentId,
    /// The squared distance to the centroid of the segment.
    pub(super) distance_squared: f64,
}

impl Ord for Candidate {
    fn cmp(&self, other: &Self) -> Ordering {
        // In priority order, not field order: the closest pixel first, ties to the lowest index.
        // Non-negative floats sort like their bits, which compare faster.
        (other.distance_squared.to_bits(), other.index, other.segment).cmp(&(
            self.distance_squared.to_bits(),
            self.index,
            self.segment,
        ))
    }
}

impl PartialOrd for Candidate {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Candidate {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Candidate {}

#[cfg(test)]
mod tests {
    use std::collections::BinaryHeap;

    use super::*;

    /// Creates a candidate of a pixel.
    fn candidate(index: u32, segment: u32, distance_squared: f64) -> Candidate {
        Candidate {
            index,
            segment: SegmentId::new(segment),
            distance_squared,
        }
    }

    #[test]
    fn test_candidates_pop_closest_first() {
        // Arrange
        let mut queue = BinaryHeap::from([candidate(0, 0, 0.2), candidate(1, 0, 0.1)]);

        // Act
        let actual = queue.pop().unwrap();

        // Assert
        assert_eq!(actual, candidate(1, 0, 0.1));
    }

    #[test]
    fn test_candidates_pop_lowest_index_then_segment_on_tie() {
        // Arrange
        let mut queue = BinaryHeap::from([
            candidate(2, 0, 0.1),
            candidate(1, 1, 0.1),
            candidate(1, 0, 0.1),
        ]);

        // Act
        let actual = queue.pop().unwrap();

        // Assert
        assert_eq!(actual, candidate(1, 0, 0.1));
    }
}
