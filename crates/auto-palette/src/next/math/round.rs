/// Rounds a value to a number of decimal places.
///
/// Unlike [`f64::round`], rounds a half up and never returns -0.0, which prints as "-0".
///
/// # Arguments
/// * `value` - The value to round.
/// * `decimals` - The number of decimal places to keep.
///
/// # Returns
/// The nearest value with up to `decimals` decimal places.
pub(crate) fn round(value: f64, decimals: i32) -> f64 {
    let scale = 10.0_f64.powi(decimals);
    (value * scale + 0.5).floor() / scale
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::down(0.123_454, 5, 0.123_45)]
    #[case::up(0.123_456, 5, 0.123_46)]
    #[case::negative(-0.123_456, 5, -0.123_46)]
    #[case::half(0.25, 1, 0.3)]
    #[case::negative_half(-0.25, 1, -0.2)]
    fn test_round(#[case] value: f64, #[case] decimals: i32, #[case] expected: f64) {
        // Act
        let actual = round(value, decimals);

        // Assert
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_round_tiny_negative_value_without_sign() {
        // Act
        let actual = round(-1e-9, 5);

        // Assert
        assert_eq!(actual.to_string(), "0");
    }
}
