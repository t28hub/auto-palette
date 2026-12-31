/// The constants of Ottosson's toe.
const K1: f64 = 0.206;
const K2: f64 = 0.03;
const K3: f64 = (1.0 + K1) / (1.0 + K2);

/// Applies Ottosson's toe, which brings OKLab's lightness close to CIELab's.
///
/// From ["Okhsv and Okhsl"](https://bottosson.github.io/posts/colorpicker/) (Björn Ottosson).
///
/// # Arguments
/// * `l` - The lightness in OKLab, from 0.0 to 1.0.
///
/// # Returns
/// The lightness after the toe, from 0.0 to 1.0.
pub(super) fn apply_toe(l: f64) -> f64 {
    let shifted = K3 * l - K1;
    0.5 * (shifted + (shifted * shifted + 4.0 * K2 * K3 * l).sqrt())
}

/// Removes Ottosson's toe, the inverse of [`apply_toe`].
///
/// # Arguments
/// * `l` - The lightness after the toe.
///
/// # Returns
/// The lightness in OKLab.
pub(super) fn remove_toe(l: f64) -> f64 {
    (l * l + K1 * l) / (K3 * (l + K2))
}

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::black(0.0, 0.0)]
    #[case::dark(0.05, 0.011_078)]
    #[case::dim(0.1, 0.029_631)]
    #[case::middle(0.5, 0.421_141)]
    #[case::white(1.0, 1.0)]
    fn test_apply_toe(#[case] l: f64, #[case] expected: f64) {
        // Act
        let actual = apply_toe(l);

        // Assert
        assert_abs_diff_eq!(actual, expected, epsilon = 1e-6);
    }

    #[rstest]
    #[case::dark(0.1)]
    #[case::middle(0.5)]
    fn test_remove_toe_inverts_apply_toe(#[case] l: f64) {
        // Act
        let actual = remove_toe(apply_toe(l));

        // Assert
        assert_abs_diff_eq!(actual, l, epsilon = 1e-12);
    }
}
