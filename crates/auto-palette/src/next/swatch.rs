use crate::next::{color::Color, image::Position};

/// A color of a palette, with where it is in the image and how much of the image it covers.
///
/// # Examples
/// ```
/// use auto_palette::next::{ImageRef, Palette};
///
/// let pixels = [
///     255, 0, 0, // Red
///     255, 0, 0, // Red
///     255, 0, 0, // Red
///     0, 0, 255, // Blue
/// ];
/// let image = ImageRef::from_rgb8(&pixels, 4, 1)?;
/// let palette = Palette::extract(image)?;
///
/// let blue = palette.swatches()[1];
/// assert_eq!(blue.color().to_hex_string(), "#0000ff");
/// assert_eq!(blue.position().x, 3);
/// assert_eq!(blue.position().y, 0);
/// assert_eq!(blue.ratio(), 0.25);
/// # Ok::<(), auto_palette::next::Error>(())
/// ```
///
/// With the `serde` feature, a swatch can be written as JSON:
///
/// ```
/// # #[cfg(feature = "serde")]
/// # {
/// use auto_palette::next::{ImageRef, Palette};
///
/// let image = ImageRef::from_rgb8(&[255, 0, 0], 1, 1)?;
/// let palette = Palette::extract(image)?;
///
/// let json = serde_json::to_string(&palette.swatches()[0])?;
/// assert_eq!(
///     json,
///     r##"{"color":"#ff0000","position":{"x":0,"y":0},"ratio":1.0}"##
/// );
/// # }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Swatch {
    /// The color that stands for an area of similar colors in the image.
    pub(crate) color: Color,
    /// A pixel well inside the area of the color.
    pub(crate) position: Position,
    /// The share of the whole image that the color stands for.
    pub(crate) ratio: f64,
    /// How much the part of the image that the color stands for stands out, from 0.0 to 1.0.
    #[cfg_attr(feature = "serde", serde(skip))]
    pub(crate) saliency: f64,
}

impl Swatch {
    /// Returns the color that stands for an area of similar colors in the image.
    ///
    /// # Returns
    /// The color, estimated from the pixels of the area.
    #[inline]
    #[must_use]
    pub const fn color(&self) -> Color {
        self.color
    }

    /// Returns where the color is in the image.
    ///
    /// In a scaled-down image, the pixel can be transparent or have another color.
    ///
    /// # Returns
    /// The pixel farthest inside the area of the color, or one near it in a scaled-down image.
    #[inline]
    #[must_use]
    pub const fn position(&self) -> Position {
        self.position
    }

    /// Returns the share of the whole image that the color stands for.
    ///
    /// The share can include other colors that the color stands for, not only its own area.
    ///
    /// Transparent pixels are ignored and not counted, and other pixels count by their opacity.
    ///
    /// # Returns
    /// The share from 0.0 to 1.0.
    #[inline]
    #[must_use]
    pub const fn ratio(&self) -> f64 {
        self.ratio
    }
}

impl PartialEq for Swatch {
    fn eq(&self, other: &Self) -> bool {
        // Users cannot see the saliency, so it must not make swatches differ.
        self.color == other.color && self.position == other.position && self.ratio == other.ratio
    }
}

/// A swatch with its score for a mood.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ScoredSwatch {
    /// The swatch.
    pub(crate) swatch: Swatch,
    /// How well the swatch meets the mood, from 0.0 to 1.0.
    pub(crate) degree: f64,
}

#[cfg(test)]
mod tests {
    use rstest::rstest;
    #[cfg(feature = "serde")]
    use serde_test::{Token, assert_ser_tokens};

    use super::*;
    use crate::next::testing::color::{BLACK, WHITE};

    /// A black swatch that covers a quarter of the image.
    const SWATCH: Swatch = Swatch {
        color: BLACK,
        position: Position::new(3, 4),
        ratio: 0.25,
        saliency: 0.5,
    };

    #[test]
    fn test_getters() {
        // Assert
        assert_eq!(SWATCH.color(), BLACK);
        assert_eq!(SWATCH.position(), Position::new(3, 4));
        assert_eq!(SWATCH.ratio(), 0.25);
    }

    #[test]
    fn test_eq_ignores_saliency() {
        // Arrange
        let other = Swatch {
            saliency: 1.0,
            ..SWATCH
        };

        // Assert
        assert_eq!(SWATCH, other);
    }

    #[rstest]
    #[case::color(Swatch { color: WHITE, ..SWATCH })]
    #[case::position(Swatch { position: Position::new(4, 3), ..SWATCH })]
    #[case::ratio(Swatch { ratio: 0.5, ..SWATCH })]
    fn test_eq_distinguishes_swatches_with_one_different_value(#[case] other: Swatch) {
        // Assert
        assert_ne!(SWATCH, other);
    }

    #[test]
    #[cfg(feature = "serde")]
    fn test_serialize() {
        // Assert
        assert_ser_tokens(
            &SWATCH,
            &[
                Token::Struct {
                    name: "Swatch",
                    len: 3,
                },
                Token::Str("color"),
                Token::Str("#000000"),
                Token::Str("position"),
                Token::Struct {
                    name: "Position",
                    len: 2,
                },
                Token::Str("x"),
                Token::U32(3),
                Token::Str("y"),
                Token::U32(4),
                Token::StructEnd,
                Token::Str("ratio"),
                Token::F64(0.25),
                Token::StructEnd,
            ],
        );
    }
}
