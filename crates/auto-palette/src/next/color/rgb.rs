use std::fmt;

use super::Srgb;

/// The largest value of an 8-bit channel.
pub(super) const MAX_CHANNEL: f64 = 255.0;

/// A color in 8-bit sRGB, the usual RGB of hex codes such as `#ff00ab`.
///
/// See [`Color`](super::Color) for an example.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[non_exhaustive]
pub struct Rgb {
    /// The red value, from 0 to 255.
    pub r: u8,
    /// The green value, from 0 to 255.
    pub g: u8,
    /// The blue value, from 0 to 255.
    pub b: u8,
}

impl Rgb {
    /// Creates a color in sRGB from its 8-bit red, green, and blue values.
    ///
    /// # Arguments
    /// * `r` - The red value, from 0 to 255.
    /// * `g` - The green value, from 0 to 255.
    /// * `b` - The blue value, from 0 to 255.
    ///
    /// # Returns
    /// An sRGB color with the given `r`, `g`, and `b` values.
    #[inline]
    pub(crate) const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
}

/// Formats the color as `rgb()` in CSS, such as `rgb(255, 0, 171)`.
impl fmt::Display for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "rgb({}, {}, {})", self.r, self.g, self.b)
    }
}

/// Rounds each channel to 8 bits, clamping values outside the gamut.
impl From<Srgb> for Rgb {
    #[inline]
    fn from(Srgb { r, g, b }: Srgb) -> Self {
        Self::new(quantize(r), quantize(g), quantize(b))
    }
}

/// Rounds one gamma-encoded channel value to 8 bits.
///
/// # Arguments
/// * `value` - The gamma-encoded value.
///
/// # Returns
/// The nearest value from 0 to 255.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the value is clamped to 0 to 255"
)]
fn quantize(value: f64) -> u8 {
    let scaled = (value.clamp(0.0, 1.0) * MAX_CHANNEL).round();
    scaled as u8
}

#[cfg(test)]
mod tests {
    use rstest::rstest;
    #[cfg(feature = "serde")]
    use serde_test::{Token, assert_ser_tokens};

    use super::*;

    #[test]
    fn test_display() {
        // Arrange
        let rgb = Rgb::new(218, 165, 32);

        // Act
        let actual = rgb.to_string();

        // Assert
        assert_eq!(actual, "rgb(218, 165, 32)");
    }

    #[rstest]
    #[case::black(0.0, 0)]
    #[case::rounds_down(100.4 / 255.0, 100)]
    #[case::rounds_up(100.6 / 255.0, 101)]
    #[case::white(1.0, 255)]
    #[case::below_gamut(-0.1, 0)]
    #[case::above_gamut(1.1, 255)]
    #[case::nan(f64::NAN, 0)]
    #[case::infinity(f64::INFINITY, 255)]
    #[case::negative_infinity(f64::NEG_INFINITY, 0)]
    fn test_from_srgb(#[case] value: f64, #[case] expected: u8) {
        // Arrange
        let srgb = Srgb::new(value, value, value);

        // Act
        let actual = Rgb::from(srgb);

        // Assert
        assert_eq!(actual, Rgb::new(expected, expected, expected));
    }

    #[test]
    #[cfg(feature = "serde")]
    fn test_serialize() {
        // Arrange
        let rgb = Rgb::new(255, 0, 64);

        // Assert
        assert_ser_tokens(
            &rgb,
            &[
                Token::Struct {
                    name: "Rgb",
                    len: 3,
                },
                Token::Str("r"),
                Token::U8(255),
                Token::Str("g"),
                Token::U8(0),
                Token::Str("b"),
                Token::U8(64),
                Token::StructEnd,
            ],
        );
    }
}
