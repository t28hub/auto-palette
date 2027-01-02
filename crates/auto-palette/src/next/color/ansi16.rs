use super::{Rgb, nearest::find_nearest};

/// A color of the 16-color palette of terminals.
///
/// The settings of the terminal decide how the color looks.
///
/// See [`Color`](super::Color) for an example.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Ansi16 {
    /// The foreground code, from 30 to 37 or from 90 to 97.
    code: u8,
}

impl Ansi16 {
    /// Returns the code that sets the text color.
    ///
    /// # Returns
    /// The code, from 30 to 37 or from 90 to 97.
    #[inline]
    #[must_use]
    pub const fn foreground(self) -> u8 {
        self.code
    }

    /// Returns the code that sets the background color.
    ///
    /// # Returns
    /// The code, from 40 to 47 or from 100 to 107.
    #[inline]
    #[must_use]
    pub const fn background(self) -> u8 {
        self.code + 10
    }
}

/// Converts to the color of the palette that looks the closest.
///
/// Compares with the
/// [default colors of Windows Terminal](https://learn.microsoft.com/en-us/windows/terminal/customize-settings/color-schemes).
impl From<Rgb> for Ansi16 {
    fn from(rgb: Rgb) -> Self {
        const PALETTE: [(u8, Rgb); 16] = [
            (30, Rgb::new(12, 12, 12)),
            (31, Rgb::new(197, 15, 31)),
            (32, Rgb::new(19, 161, 14)),
            (33, Rgb::new(193, 156, 0)),
            (34, Rgb::new(0, 55, 218)),
            (35, Rgb::new(136, 23, 152)),
            (36, Rgb::new(58, 150, 221)),
            (37, Rgb::new(204, 204, 204)),
            (90, Rgb::new(118, 118, 118)),
            (91, Rgb::new(231, 72, 86)),
            (92, Rgb::new(22, 198, 12)),
            (93, Rgb::new(249, 241, 165)),
            (94, Rgb::new(59, 120, 255)),
            (95, Rgb::new(180, 0, 158)),
            (96, Rgb::new(97, 214, 214)),
            (97, Rgb::new(242, 242, 242)),
        ];

        let code = find_nearest(rgb, PALETTE);
        Self { code }
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;
    #[cfg(feature = "serde")]
    use serde_test::{Token, assert_ser_tokens};

    use super::*;

    #[rstest]
    #[case::red(31, 41)]
    #[case::bright_red(91, 101)]
    fn test_background(#[case] code: u8, #[case] expected: u8) {
        // Arrange
        let ansi16 = Ansi16 { code };

        // Act
        let actual = ansi16.background();

        // Assert
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case::black(Rgb::new(0, 0, 0), 30)]
    #[case::gray(Rgb::new(128, 128, 128), 90)]
    #[case::near_gray(Rgb::new(127, 127, 127), 90)]
    #[case::silver(Rgb::new(192, 192, 192), 37)]
    #[case::white(Rgb::new(255, 255, 255), 97)]
    #[case::red(Rgb::new(255, 0, 0), 91)]
    #[case::dark_red(Rgb::new(100, 0, 0), 31)]
    #[case::orange(Rgb::new(255, 165, 0), 33)]
    #[case::yellow(Rgb::new(255, 255, 0), 93)]
    #[case::lime(Rgb::new(0, 255, 0), 92)]
    #[case::darkgreen(Rgb::new(0, 100, 0), 32)]
    #[case::cyan(Rgb::new(0, 255, 255), 96)]
    #[case::blue(Rgb::new(0, 0, 255), 34)]
    #[case::magenta(Rgb::new(255, 0, 255), 95)]
    #[case::purple(Rgb::new(128, 0, 128), 35)]
    fn test_from_rgb(#[case] rgb: Rgb, #[case] expected: u8) {
        // Act
        let actual = Ansi16::from(rgb);

        // Assert
        assert_eq!(actual.foreground(), expected);
    }

    #[rstest]
    #[case::black(Rgb::new(12, 12, 12), 30)]
    #[case::red(Rgb::new(197, 15, 31), 31)]
    #[case::green(Rgb::new(19, 161, 14), 32)]
    #[case::yellow(Rgb::new(193, 156, 0), 33)]
    #[case::blue(Rgb::new(0, 55, 218), 34)]
    #[case::magenta(Rgb::new(136, 23, 152), 35)]
    #[case::cyan(Rgb::new(58, 150, 221), 36)]
    #[case::white(Rgb::new(204, 204, 204), 37)]
    #[case::bright_black(Rgb::new(118, 118, 118), 90)]
    #[case::bright_red(Rgb::new(231, 72, 86), 91)]
    #[case::bright_green(Rgb::new(22, 198, 12), 92)]
    #[case::bright_yellow(Rgb::new(249, 241, 165), 93)]
    #[case::bright_blue(Rgb::new(59, 120, 255), 94)]
    #[case::bright_magenta(Rgb::new(180, 0, 158), 95)]
    #[case::bright_cyan(Rgb::new(97, 214, 214), 96)]
    #[case::bright_white(Rgb::new(242, 242, 242), 97)]
    fn test_from_rgb_keeps_palette_colors(#[case] rgb: Rgb, #[case] expected: u8) {
        // Act
        let actual = Ansi16::from(rgb);

        // Assert
        assert_eq!(actual.foreground(), expected);
    }

    #[test]
    #[cfg(feature = "serde")]
    fn test_serialize() {
        // Arrange
        let ansi16 = Ansi16 { code: 91 };

        // Assert
        assert_ser_tokens(
            &ansi16,
            &[
                Token::Struct {
                    name: "Ansi16",
                    len: 1,
                },
                Token::Str("code"),
                Token::U8(91),
                Token::StructEnd,
            ],
        );
    }
}
