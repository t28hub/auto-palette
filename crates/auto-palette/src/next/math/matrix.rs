use std::ops::Mul;

use super::Vector;

/// A matrix of `N` rows and `M` columns.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Matrix<const N: usize, const M: usize>(pub(crate) [[f64; M]; N]);

impl<const N: usize, const M: usize> Mul<Vector<M>> for Matrix<N, M> {
    type Output = Vector<N>;

    #[inline]
    fn mul(self, vector: Vector<M>) -> Vector<N> {
        Vector(std::array::from_fn(|row| {
            (0..M)
                .map(|column| self.0[row][column] * vector.0[column])
                .sum()
        }))
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::square(
        Matrix([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [7.0, 8.0, 9.0]]),
        Vector([1.0, 2.0, 3.0]),
        Vector([14.0, 32.0, 50.0])
    )]
    #[case::wide(
        Matrix([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]),
        Vector([1.0, 2.0, 3.0]),
        Vector([14.0, 32.0])
    )]
    #[case::tall(
        Matrix([[1.0, 2.0], [3.0, 4.0], [5.0, 6.0]]),
        Vector([1.0, 2.0]),
        Vector([5.0, 11.0, 17.0])
    )]
    fn test_mul<const N: usize, const M: usize>(
        #[case] matrix: Matrix<N, M>,
        #[case] vector: Vector<M>,
        #[case] expected: Vector<N>,
    ) {
        // Act
        let actual = matrix * vector;

        // Assert
        assert_eq!(actual, expected);
    }
}
