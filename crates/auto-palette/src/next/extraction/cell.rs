use std::ops::Range;

/// Finds the source pixels that fall in one scaled pixel along one side.
///
/// # Arguments
/// * `index` - The scaled index.
/// * `target` - The number of scaled pixels along the side, at least one.
/// * `source` - The number of source pixels along the same side, at least `target`.
///
/// # Returns
/// The source indices of the cell, at least one.
pub(super) fn find_cell(index: u32, target: u32, source: u32) -> Range<u32> {
    let (target, source) = (u64::from(target), u64::from(source));
    // The first source index that falls in `index` or a later scaled index.
    let find_first = |index: u64| (index * source).div_ceil(target) as u32;
    find_first(u64::from(index))..find_first(u64::from(index) + 1)
}

/// Finds the source pixel at the center of one scaled pixel along one side.
///
/// # Arguments
/// * `index` - The scaled index.
/// * `target` - The number of scaled pixels along the side, at least one.
/// * `source` - The number of source pixels along the same side, at least `target`.
///
/// # Returns
/// The middle source index of the cell, the later one of an even number.
pub(super) fn find_center(index: u32, target: u32, source: u32) -> u32 {
    let cell = find_cell(index, target, source);
    cell.start + (cell.end - cell.start) / 2
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::same_size(1, 4, 4, 1..2)]
    #[case::four_into_two(1, 2, 4, 2..4)]
    #[case::five_into_two_first(0, 2, 5, 0..3)]
    #[case::five_into_two_second(1, 2, 5, 3..5)]
    #[case::one_more_source(1, 256, 257, 2..3)]
    fn test_find_cell(
        #[case] index: u32,
        #[case] target: u32,
        #[case] source: u32,
        #[case] expected: Range<u32>,
    ) {
        // Act
        let actual = find_cell(index, target, source);

        // Assert
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_find_cell_covers_every_source_once() {
        // Act
        let actual: Vec<u32> = (0..3).flat_map(|index| find_cell(index, 3, 7)).collect();

        // Assert
        assert_eq!(actual, (0..7).collect::<Vec<u32>>());
    }

    #[rstest]
    #[case::same_size(1, 4, 4, 1)]
    #[case::odd_cell(0, 2, 5, 1)]
    #[case::even_cell(1, 2, 4, 3)]
    #[case::one_more_source(1, 256, 257, 2)]
    fn test_find_center(
        #[case] index: u32,
        #[case] target: u32,
        #[case] source: u32,
        #[case] expected: u32,
    ) {
        // Act
        let actual = find_center(index, target, source);

        // Assert
        assert_eq!(actual, expected);
    }
}
