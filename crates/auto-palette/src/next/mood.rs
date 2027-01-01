use std::ops::{Bound, Not, RangeBounds};

use crate::next::color::{Color, Okhsv};

/// A condition on colors, which a color meets to a degree from 0.0 to 1.0.
///
/// The presets and conditions on ranges of Okhsv values combine with [`Self::and`], [`Self::or`],
/// and `!`. Grays meet no preset.
///
/// # Examples
/// ```
/// use auto_palette::next::{ImageRef, Mood, Palette, SwatchQuery};
///
/// let pixels = [
///     100, 0, 0, // Dark red
///     10, 0, 0, // Almost black
/// ];
/// let image = ImageRef::from_rgb8(&pixels, 2, 1)?;
/// let palette = Palette::extract(image)?;
///
/// // Dark or muted colors, but not almost black ones.
/// let mood = Mood::DARK.or(Mood::MUTED).and(!Mood::value(..0.2));
/// let almost_black = palette.swatches()[1].color();
/// assert_eq!(mood.score(almost_black), 0.0);
///
/// let swatches = palette.select_swatches(SwatchQuery::new(6).mood(mood));
/// assert_eq!(swatches.len(), 1);
/// assert_eq!(swatches[0].color().to_hex_string(), "#640000");
/// # Ok::<(), auto_palette::next::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Mood(Expression);

impl Mood {
    /// Colors with much black in them.
    pub const DARK: Self = Self(Expression::Preset(Preset::Dark));

    /// Colors with much white and little black in them.
    pub const LIGHT: Self = Self(Expression::Preset(Preset::Light));

    /// Colors dulled with gray, with some white and some black in them.
    pub const MUTED: Self = Self(Expression::Preset(Preset::Muted));

    /// Colors with very much white and almost no black in them.
    pub const PASTEL: Self = Self(Expression::Preset(Preset::Pastel));

    /// Colors close to the most vivid color of their hue.
    pub const VIVID: Self = Self(Expression::Preset(Preset::Vivid));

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
    /// The degree of a preset.
    Preset(Preset),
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
            Self::Preset(preset) => preset.score(okhsv),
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

/// A condition defined in advance.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Preset {
    /// See [`Mood::DARK`].
    Dark,
    /// See [`Mood::LIGHT`].
    Light,
    /// See [`Mood::MUTED`].
    Muted,
    /// See [`Mood::PASTEL`].
    Pastel,
    /// See [`Mood::VIVID`].
    Vivid,
}

impl Preset {
    /// Measures how well a color meets the preset.
    ///
    /// # Arguments
    /// * `okhsv` - The color in Okhsv.
    ///
    /// # Returns
    /// The degree from 0.0 to 1.0, and 0.0 for grays.
    fn score(self, okhsv: Okhsv) -> f64 {
        // The amounts of pure color, white, and black in the color, adding up to 1.0 as in HWB.
        let pure = okhsv.s * okhsv.v;
        let white = (1.0 - okhsv.s) * okhsv.v;
        let black = 1.0 - okhsv.v;

        let degree = match self {
            Self::Dark => smoothstep(0.35, 0.65, black),
            Self::Light => {
                let much_white = smoothstep(0.2, 0.4, white);
                let little_black = 1.0 - smoothstep(0.15, 0.3, black);
                much_white.min(little_black)
            }
            Self::Muted => {
                let some_white = smoothstep(0.05, 0.2, white);
                let some_black = smoothstep(0.1, 0.3, black);
                let little_pure = 1.0 - smoothstep(0.4, 0.6, pure);
                some_white.min(some_black).min(little_pure)
            }
            Self::Pastel => {
                let very_much_white = gaussian(0.75, 0.12, white);
                let almost_no_black = 1.0 - smoothstep(0.1, 0.2, black);
                very_much_white.min(almost_no_black)
            }
            Self::Vivid => smoothstep(0.45, 0.75, pure),
        };
        let chromatic = smoothstep(0.04, 0.1, okhsv.s);
        degree.min(chromatic)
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

/// Rises smoothly from 0.0 to 1.0 between two edges.
///
/// # Arguments
/// * `start` - The edge at and below which the result is 0.0.
/// * `end` - The edge at and above which the result is 1.0.
/// * `x` - The value to measure.
///
/// # Returns
/// `3t² - 2t³`, where `t` is where `x` lies from `start` to `end`, clamped to 0.0 through 1.0.
fn smoothstep(start: f64, end: f64, x: f64) -> f64 {
    let t = ((x - start) / (end - start)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Peaks at 1.0 at a center and falls smoothly toward 0.0 away from it.
///
/// # Arguments
/// * `center` - The value at which the result is 1.0.
/// * `width` - The standard deviation, with the result 0.5 about 1.18 widths from `center`.
/// * `x` - The value to measure.
///
/// # Returns
/// `exp(-z² / 2)`, where `z` is how many widths `x` lies from `center`.
fn gaussian(center: f64, width: f64, x: f64) -> f64 {
    let z = (x - center) / width;
    (-0.5 * z * z).exp()
}

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;
    use rstest::rstest;

    use super::*;
    use crate::next::{
        color::Hue,
        testing::color::{BLACK, WHITE},
    };

    /// Creates a color in Okhsv from its saturation and value, with a hue of 0.0.
    fn okhsv(s: f64, v: f64) -> Okhsv {
        Okhsv::new(Hue::from_degrees(0.0), s, v)
    }

    #[rstest]
    #[case::dark_black(Mood::DARK, okhsv(0.0, 0.0))]
    #[case::light_white(Mood::LIGHT, okhsv(0.0, 1.0))]
    #[case::muted_gray(Mood::MUTED, okhsv(0.0, 0.5))]
    #[case::pastel_white(Mood::PASTEL, okhsv(0.0, 1.0))]
    #[case::vivid_white(Mood::VIVID, okhsv(0.0, 1.0))]
    fn test_presets_score_grays_zero(#[case] mood: Mood, #[case] okhsv: Okhsv) {
        // Act
        let actual = mood.0.score(okhsv);

        // Assert
        assert_eq!(actual, 0.0);
    }

    #[rstest]
    #[case::much_black(okhsv(1.0, 0.2), 1.0)]
    #[case::no_black(okhsv(1.0, 1.0), 0.0)]
    fn test_dark_scores_colors_with_much_black(#[case] okhsv: Okhsv, #[case] expected: f64) {
        // Act
        let actual = Mood::DARK.0.score(okhsv);

        // Assert
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case::much_white(okhsv(0.4, 1.0), 1.0)]
    #[case::much_black(okhsv(0.4, 0.6), 0.0)]
    fn test_light_scores_colors_with_white_but_little_black(
        #[case] okhsv: Okhsv,
        #[case] expected: f64,
    ) {
        // Act
        let actual = Mood::LIGHT.0.score(okhsv);

        // Assert
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case::white_and_black(okhsv(0.5, 0.5), 1.0)]
    #[case::no_black(okhsv(0.3, 1.0), 0.0)]
    fn test_muted_scores_colors_with_white_and_black(#[case] okhsv: Okhsv, #[case] expected: f64) {
        // Act
        let actual = Mood::MUTED.0.score(okhsv);

        // Assert
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case::typical(okhsv(0.25, 1.0), 1.0)]
    #[case::less_white(okhsv(0.37, 1.0), 0.606_530_659_7)]
    #[case::some_black(okhsv(0.25, 0.7), 0.0)]
    fn test_pastel_scores_colors_near_typical_white(#[case] okhsv: Okhsv, #[case] expected: f64) {
        // Act
        let actual = Mood::PASTEL.0.score(okhsv);

        // Assert
        assert_abs_diff_eq!(actual, expected, epsilon = 1e-9);
    }

    #[rstest]
    #[case::pure(okhsv(1.0, 1.0), 1.0)]
    #[case::dark(okhsv(1.0, 0.4), 0.0)]
    fn test_vivid_scores_colors_with_much_pure_color(#[case] okhsv: Okhsv, #[case] expected: f64) {
        // Act
        let actual = Mood::VIVID.0.score(okhsv);

        // Assert
        assert_eq!(actual, expected);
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

    #[rstest]
    #[case::below(0.0, 0.0)]
    #[case::middle(0.5, 0.5)]
    #[case::above(1.0, 1.0)]
    fn test_smoothstep(#[case] x: f64, #[case] expected: f64) {
        // Act
        let actual = smoothstep(0.25, 0.75, x);

        // Assert
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case::center(0.5, 1.0)]
    #[case::one_width_below(0.25, 0.606_530_659_7)]
    #[case::one_width_above(0.75, 0.606_530_659_7)]
    fn test_gaussian(#[case] x: f64, #[case] expected: f64) {
        // Act
        let actual = gaussian(0.5, 0.25, x);

        // Assert
        assert_abs_diff_eq!(actual, expected, epsilon = 1e-9);
    }
}
