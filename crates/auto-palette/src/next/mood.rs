use std::ops::{Bound, Not, RangeBounds};

use crate::next::color::{Color, Okhsv};

/// A condition on colors, which a color meets to a degree from 0.0 to 1.0.
///
/// Conditions on ranges of Okhsv values combine with [`Self::and`], [`Self::or`], and `!`.
#[derive(Debug, Clone, PartialEq)]
pub struct Mood(Expression);

impl Mood {
    /// Creates a condition on the Okhsv saturation of colors.
    ///
    /// # Arguments
    /// * `range` - The range of [`Okhsv::s`], from 0.0 to 1.0.
    ///
    /// # Returns
    /// A condition that the colors with a saturation in `range` meet fully, and others not at all.
    #[must_use]
    pub fn saturation(range: impl RangeBounds<f64>) -> Self {
        Self(Expression::Range(Quantity::Saturation, bounds(&range)))
    }

    /// Creates a condition on the Okhsv value of colors.
    ///
    /// # Arguments
    /// * `range` - The range of [`Okhsv::v`], from 0.0 to 1.0.
    ///
    /// # Returns
    /// A condition that the colors with a value in `range` meet fully, and others not at all.
    #[must_use]
    pub fn value(range: impl RangeBounds<f64>) -> Self {
        Self(Expression::Range(Quantity::Value, bounds(&range)))
    }

    /// Combines the condition with another that the colors must meet as well.
    ///
    /// # Arguments
    /// * `other` - The other condition.
    ///
    /// # Returns
    /// A condition that a color meets to the smaller of its degrees for the two.
    #[must_use]
    pub fn and(self, other: Self) -> Self {
        Self(Expression::And(Box::new(self.0), Box::new(other.0)))
    }

    /// Combines the condition with another that the colors can meet instead.
    ///
    /// # Arguments
    /// * `other` - The other condition.
    ///
    /// # Returns
    /// A condition that a color meets to the larger of its degrees for the two.
    #[must_use]
    pub fn or(self, other: Self) -> Self {
        Self(Expression::Or(Box::new(self.0), Box::new(other.0)))
    }

    /// Measures how well a color meets the condition.
    ///
    /// # Arguments
    /// * `color` - The color to measure.
    ///
    /// # Returns
    /// The degree from 0.0 for not at all to 1.0 for fully.
    #[must_use]
    pub fn score(&self, color: Color) -> f64 {
        self.0.score(color.to_okhsv())
    }
}

/// Negates the condition, which a color then meets to 1.0 minus its degree.
impl Not for Mood {
    type Output = Self;

    fn not(self) -> Self {
        Self(Expression::Not(Box::new(self.0)))
    }
}

/// A condition, as a tree of conditions on Okhsv values.
#[derive(Debug, Clone, PartialEq)]
enum Expression {
    /// The smaller degree of two conditions.
    And(Box<Expression>, Box<Expression>),
    /// 1.0 minus the degree of a condition.
    Not(Box<Expression>),
    /// The larger degree of two conditions.
    Or(Box<Expression>, Box<Expression>),
    /// 1.0 for a value in the range, and 0.0 otherwise.
    Range(Quantity, (Bound<f64>, Bound<f64>)),
}

impl Expression {
    /// Measures how well a color meets the condition.
    ///
    /// # Arguments
    /// * `okhsv` - The color in Okhsv.
    ///
    /// # Returns
    /// The degree from 0.0 to 1.0.
    fn score(&self, okhsv: Okhsv) -> f64 {
        match self {
            Self::And(first, second) => {
                let first_score = first.score(okhsv);
                let second_score = second.score(okhsv);
                first_score.min(second_score)
            }
            Self::Not(condition) => {
                let score = condition.score(okhsv);
                1.0 - score
            }
            Self::Or(first, second) => {
                let first_score = first.score(okhsv);
                let second_score = second.score(okhsv);
                first_score.max(second_score)
            }
            Self::Range(quantity, bounds) => {
                let measurement = quantity.measure(okhsv);
                if bounds.contains(&measurement) {
                    1.0
                } else {
                    0.0
                }
            }
        }
    }
}

/// An Okhsv value that a condition is on.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Quantity {
    /// The saturation.
    Saturation,
    /// The value.
    Value,
}

impl Quantity {
    /// Measures the quantity of a color.
    ///
    /// # Arguments
    /// * `okhsv` - The color in Okhsv.
    ///
    /// # Returns
    /// The saturation or the value of `okhsv`.
    fn measure(self, okhsv: Okhsv) -> f64 {
        match self {
            Self::Saturation => okhsv.s,
            Self::Value => okhsv.v,
        }
    }
}

/// Copies the bounds of a range, so the condition does not depend on the type of the range.
///
/// # Arguments
/// * `range` - The range to copy.
///
/// # Returns
/// The start and end bounds of `range`.
fn bounds(range: &impl RangeBounds<f64>) -> (Bound<f64>, Bound<f64>) {
    (range.start_bound().cloned(), range.end_bound().cloned())
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;
    use crate::next::testing::color::{BLACK, WHITE};

    /// Creates a color in Okhsv from its saturation and value, with a hue of 0.0.
    fn okhsv(s: f64, v: f64) -> Okhsv {
        Okhsv::new(0.0, s, v)
    }

    #[rstest]
    #[case::start(okhsv(0.0, 1.0), 1.0)]
    #[case::inside(okhsv(0.25, 1.0), 1.0)]
    #[case::above(okhsv(1.0, 1.0), 0.0)]
    fn test_saturation_scores_colors_in_range(#[case] okhsv: Okhsv, #[case] expected: f64) {
        // Arrange
        let mood = Mood::saturation(0.0..0.5);

        // Act
        let actual = mood.0.score(okhsv);

        // Assert
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case::start(okhsv(0.0, 0.0), 1.0)]
    #[case::inside(okhsv(0.0, 0.25), 1.0)]
    #[case::above(okhsv(0.0, 1.0), 0.0)]
    fn test_value_scores_colors_in_range(#[case] okhsv: Okhsv, #[case] expected: f64) {
        // Arrange
        let mood = Mood::value(0.0..0.5);

        // Act
        let actual = mood.0.score(okhsv);

        // Assert
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case::both(okhsv(1.0, 0.25), 1.0)]
    #[case::first(okhsv(1.0, 1.0), 0.0)]
    #[case::second(okhsv(0.0, 0.25), 0.0)]
    fn test_and_scores_smaller_degree(#[case] okhsv: Okhsv, #[case] expected: f64) {
        // Arrange
        let mood = Mood::saturation(0.5..).and(Mood::value(..0.5));

        // Act
        let actual = mood.0.score(okhsv);

        // Assert
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case::first(okhsv(1.0, 1.0), 1.0)]
    #[case::second(okhsv(0.0, 0.25), 1.0)]
    #[case::neither(okhsv(0.0, 1.0), 0.0)]
    fn test_or_scores_larger_degree(#[case] okhsv: Okhsv, #[case] expected: f64) {
        // Arrange
        let mood = Mood::saturation(0.5..).or(Mood::value(..0.5));

        // Act
        let actual = mood.0.score(okhsv);

        // Assert
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case::black(BLACK, 1.0)]
    #[case::white(WHITE, 0.0)]
    fn test_score_measures_color_in_okhsv(#[case] color: Color, #[case] expected: f64) {
        // Arrange
        let mood = Mood::value(..0.5);

        // Act
        let actual = mood.score(color);

        // Assert
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case::outside(okhsv(0.0, 1.0), 1.0)]
    #[case::inside(okhsv(1.0, 1.0), 0.0)]
    fn test_not_scores_one_minus_degree(#[case] okhsv: Okhsv, #[case] expected: f64) {
        // Arrange
        let mood = !Mood::saturation(0.5..);

        // Act
        let actual = mood.0.score(okhsv);

        // Assert
        assert_eq!(actual, expected);
    }
}
