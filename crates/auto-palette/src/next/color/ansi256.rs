use super::{Color, DeltaE, LinearRgb, Rgb};

/// The first code of the 6×6×6 color cube.
const FIRST_CUBE_CODE: u8 = 16;

/// The first code of the 24 grays.
const FIRST_GRAY_CODE: u8 = 232;

/// A color of the 256-color palette of terminals.
///
/// Never one of the first 16 colors, which depend on the settings of the terminal.
///
/// See [`Color`] for an example.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Ansi256 {
    /// The code, from 16 to 255.
    code: u8,
}

impl Ansi256 {
    /// Returns the code of the color.
    ///
    /// # Returns
    /// The code, from 16 to 255, for escape sequences such as `38;5;{code}` and `48;5;{code}`.
    #[inline]
    #[must_use]
    pub const fn code(self) -> u8 {
        self.code
    }

    /// Converts the color to sRGB.
    ///
    /// Uses the formula of
    /// [xterm](https://github.com/ThomasDickey/xterm-snapshots/blob/master/256colres.pl).
    ///
    /// # Returns
    /// The color in sRGB.
    const fn to_rgb(self) -> Rgb {
        if self.code >= FIRST_GRAY_CODE {
            let level = 8 + 10 * (self.code - FIRST_GRAY_CODE);
            return Rgb::new(level, level, level);
        }

        let index = self.code - FIRST_CUBE_CODE;
        let r = compute_cube_level(index / 36);
        let g = compute_cube_level(index / 6 % 6);
        let b = compute_cube_level(index % 6);
        Rgb::new(r, g, b)
    }
}

/// Computes a channel value of the color cube.
///
/// # Arguments
/// * `step` - The position along an edge of the cube, from 0 to 5.
///
/// # Returns
/// The channel value: 0, 95, 135, 175, 215, or 255.
const fn compute_cube_level(step: u8) -> u8 {
    if step == 0 { 0 } else { 55 + 40 * step }
}

/// Converts to the color of the palette that looks the closest.
impl From<Rgb> for Ansi256 {
    fn from(rgb: Rgb) -> Self {
        let color = Color::from_linear_rgb(LinearRgb::from(rgb));
        let (nearest, _) = (FIRST_CUBE_CODE..=u8::MAX)
            .map(|code| {
                let candidate = Self { code };
                let sample = Color::from_linear_rgb(LinearRgb::from(candidate.to_rgb()));
                (candidate, DeltaE::Okr2.difference(color, sample))
            })
            .min_by(|(_, first), (_, second)| first.total_cmp(second))
            .expect("the palette has colors");
        nearest
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;
    #[cfg(feature = "serde")]
    use serde_test::{Token, assert_ser_tokens};

    use super::*;

    #[rstest]
    #[case::first_cube_color(16, Rgb::new(0, 0, 0))]
    #[case::blue_step(17, Rgb::new(0, 0, 95))]
    #[case::green_step(22, Rgb::new(0, 95, 0))]
    #[case::red_step(52, Rgb::new(95, 0, 0))]
    #[case::mixed(110, Rgb::new(135, 175, 215))]
    #[case::last_cube_color(231, Rgb::new(255, 255, 255))]
    #[case::first_gray(232, Rgb::new(8, 8, 8))]
    #[case::last_gray(255, Rgb::new(238, 238, 238))]
    fn test_to_rgb(#[case] code: u8, #[case] expected: Rgb) {
        // Arrange
        let ansi256 = Ansi256 { code };

        // Act
        let actual = ansi256.to_rgb();

        // Assert
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case::black(Rgb::new(0, 0, 0), 16)]
    #[case::near_black(Rgb::new(4, 4, 4), 232)]
    #[case::middle_gray(Rgb::new(128, 128, 128), 244)]
    #[case::near_white(Rgb::new(247, 247, 247), 231)]
    #[case::white(Rgb::new(255, 255, 255), 231)]
    #[case::red(Rgb::new(255, 0, 0), 196)]
    #[case::near_red(Rgb::new(254, 0, 0), 196)]
    #[case::yellow(Rgb::new(255, 255, 0), 226)]
    #[case::lime(Rgb::new(0, 255, 0), 46)]
    #[case::cyan(Rgb::new(0, 255, 255), 51)]
    #[case::blue(Rgb::new(0, 0, 255), 21)]
    #[case::magenta(Rgb::new(255, 0, 255), 201)]
    #[case::hotpink(Rgb::new(255, 105, 180), 205)]
    #[case::below_step_boundary(Rgb::new(114, 0, 0), 52)]
    #[case::above_step_boundary(Rgb::new(115, 0, 0), 88)]
    fn test_from_rgb(#[case] rgb: Rgb, #[case] expected: u8) {
        // Act
        let actual = Ansi256::from(rgb);

        // Assert
        assert_eq!(actual.code(), expected);
    }

    #[test]
    fn test_from_rgb_keeps_palette_colors() {
        for code in 16..=255 {
            // Arrange
            let rgb = Ansi256 { code }.to_rgb();

            // Act
            let actual = Ansi256::from(rgb);

            // Assert
            assert_eq!(actual.code(), code);
        }
    }

    #[test]
    #[cfg(feature = "serde")]
    fn test_serialize() {
        // Arrange
        let ansi256 = Ansi256 { code: 196 };

        // Assert
        assert_ser_tokens(
            &ansi256,
            &[
                Token::Struct {
                    name: "Ansi256",
                    len: 1,
                },
                Token::Str("code"),
                Token::U8(196),
                Token::StructEnd,
            ],
        );
    }
}
