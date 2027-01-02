//! Colors and the spaces they convert between.
//!
//! Each space converts only to its neighbors with `From`, and a farther space is reached by
//! chaining them, so a new space adds a few conversions, not one for every other space. Only the
//! directions in use are implemented. [`Color`] holds OKLab and reads the other spaces through
//! these conversions.
//!
//! ```text
//! Rgb → LinearRgb ⇄ Oklab ⇄ Oklch → Okhsv
//! Hsl ← Rgb ← Srgb ⇄ LinearRgb
//! Hsv ← Rgb
//! Hwb ← Rgb
//! Cmyk ← Rgb
//! Ansi16 ← Rgb
//! Ansi256 ← Rgb
//! Lch ← Lab ← LinearRgb
//! Xyz ← LinearRgb
//! ```

mod alpha_color;
mod ansi16;
mod ansi256;
mod cmyk;
mod delta_e;
mod gamut;
mod hsl;
mod hsv;
mod hue;
mod hwb;
mod lab;
mod lch;
mod linear_rgb;
mod nearest;
mod okhsv;
mod oklab;
mod oklch;
mod rgb;
mod srgb;
mod toe;
mod white_point;
mod xyz;

use std::fmt;

pub(crate) use self::{
    alpha_color::AlphaColor,
    delta_e::DeltaE,
    gamut::GamutMapping,
    linear_rgb::LinearRgb,
    srgb::Srgb,
    white_point::WhitePoint,
};
pub use self::{
    ansi16::Ansi16,
    ansi256::Ansi256,
    cmyk::Cmyk,
    hsl::Hsl,
    hsv::Hsv,
    hue::Hue,
    hwb::Hwb,
    lab::Lab,
    lch::Lch,
    okhsv::Okhsv,
    oklab::Oklab,
    oklch::Oklch,
    rgb::Rgb,
    xyz::Xyz,
};

/// A color, read as RGB, HSL, HSV, HWB, CMYK, CIELAB, CIELCh, CIE XYZ, OKLab, OKLCh, Okhsv, ANSI
/// 16, or ANSI 256.
///
/// `==` compares the OKLab values, so colors with the same hex string can still differ.
///
/// # Examples
/// ```
/// use auto_palette::next::{ImageRef, Palette};
///
/// let image = ImageRef::from_rgb8(&[255, 0, 0], 1, 1)?;
/// let palette = Palette::extract(image)?;
///
/// let color = palette.swatches()[0].color();
/// assert_eq!(color.to_string(), "#ff0000");
/// assert_eq!(color.to_rgb().to_string(), "rgb(255, 0, 0)");
/// assert_eq!(color.to_hsl().to_string(), "hsl(0 100% 50%)");
/// assert_eq!(color.to_hsl().h.to_degrees(), 0.0);
/// assert_eq!(color.to_hsv().to_string(), "hsv(0 100% 100%)");
/// assert_eq!(color.to_hwb().to_string(), "hwb(0 0% 0%)");
/// assert_eq!(color.to_cmyk().to_string(), "cmyk(0% 100% 100% 0%)");
/// assert_eq!(color.to_lab().to_string(), "lab(54.29 80.8 69.89)");
/// assert_eq!(color.to_lch().to_string(), "lch(54.29 106.84 40.86)");
/// assert_eq!(
///     color.to_xyz().to_string(),
///     "color(xyz 0.41239 0.21264 0.01933)"
/// );
/// assert_eq!(
///     color.to_oklab().to_string(),
///     "oklab(0.62796 0.22486 0.12585)"
/// );
/// assert_eq!(color.to_oklch().to_string(), "oklch(0.62796 0.25768 29.23)");
/// assert_eq!(format!("{:.2}", color.to_okhsv().s), "1.00");
/// assert_eq!(color.to_ansi16().foreground(), 91);
/// assert_eq!(color.to_ansi256().code(), 196);
/// # Ok::<(), auto_palette::next::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color(
    /// The color in OKLab, always with finite values.
    Oklab,
);

impl Color {
    /// Black.
    pub(crate) const BLACK: Self = Self(Oklab::new(0.0, 0.0, 0.0));

    /// Creates a color from OKLab.
    ///
    /// # Arguments
    /// * `oklab` - The color in OKLab, with finite values.
    ///
    /// # Returns
    /// The color with the given OKLab values.
    #[inline]
    pub(crate) const fn from_oklab(oklab: Oklab) -> Self {
        debug_assert!(
            oklab.l.is_finite() && oklab.a.is_finite() && oklab.b.is_finite(),
            "a color needs finite OKLab values"
        );
        Self(oklab)
    }

    /// Creates a color from linear sRGB.
    ///
    /// # Arguments
    /// * `rgb` - The color in linear sRGB, with finite values.
    ///
    /// # Returns
    /// The color converted from `rgb`.
    #[inline]
    pub(crate) fn from_linear_rgb(rgb: LinearRgb) -> Self {
        Self::from_oklab(Oklab::from(rgb))
    }

    /// Converts the color to OKLab.
    ///
    /// # Returns
    /// The color in OKLab.
    #[inline]
    #[must_use]
    pub const fn to_oklab(self) -> Oklab {
        self.0
    }

    /// Converts the color to OKLCh.
    ///
    /// # Returns
    /// The color in OKLCh.
    #[inline]
    #[must_use]
    pub fn to_oklch(self) -> Oklch {
        Oklch::from(self.0)
    }

    /// Converts the color to Okhsv.
    ///
    /// # Returns
    /// The color in Okhsv.
    #[inline]
    #[must_use]
    pub fn to_okhsv(self) -> Okhsv {
        Okhsv::from(self.to_oklch())
    }

    /// Converts the color to 8-bit sRGB.
    ///
    /// A color too vivid for sRGB becomes less vivid while its lightness and hue look the same,
    /// by the gamut mapping of [CSS Color 4](https://www.w3.org/TR/css-color-4/#binsearch).
    ///
    /// # Returns
    /// The color in sRGB.
    #[must_use]
    pub fn to_rgb(self) -> Rgb {
        let srgb = GamutMapping::default().map(self.to_oklch());
        Rgb::from(srgb)
    }

    /// Converts the color to HSL.
    ///
    /// # Returns
    /// The values of [`Color::to_rgb`] in HSL.
    #[inline]
    #[must_use]
    pub fn to_hsl(self) -> Hsl {
        Hsl::from(self.to_rgb())
    }

    /// Converts the color to HSV.
    ///
    /// # Returns
    /// The values of [`Color::to_rgb`] in HSV.
    #[inline]
    #[must_use]
    pub fn to_hsv(self) -> Hsv {
        Hsv::from(self.to_rgb())
    }

    /// Converts the color to HWB.
    ///
    /// # Returns
    /// The values of [`Color::to_rgb`] in HWB.
    #[inline]
    #[must_use]
    pub fn to_hwb(self) -> Hwb {
        Hwb::from(self.to_rgb())
    }

    /// Converts the color to CMYK.
    ///
    /// # Returns
    /// The values of [`Color::to_rgb`] in CMYK.
    #[inline]
    #[must_use]
    pub fn to_cmyk(self) -> Cmyk {
        Cmyk::from(self.to_rgb())
    }

    /// Converts the color to CIELAB.
    ///
    /// # Returns
    /// The color in CIELAB, with the D50 white point.
    #[inline]
    #[must_use]
    pub fn to_lab(self) -> Lab {
        Lab::from(LinearRgb::from(self.0))
    }

    /// Converts the color to CIELCh.
    ///
    /// # Returns
    /// The values of [`Color::to_lab`] in CIELCh.
    #[inline]
    #[must_use]
    pub fn to_lch(self) -> Lch {
        Lch::from(self.to_lab())
    }

    /// Converts the color to CIE XYZ.
    ///
    /// # Returns
    /// The color in CIE XYZ, with the D65 white point.
    #[inline]
    #[must_use]
    pub fn to_xyz(self) -> Xyz {
        Xyz::from(LinearRgb::from(self.0))
    }

    /// Converts the color to the 16-color palette of terminals.
    ///
    /// # Returns
    /// The color of the palette that looks the closest to [`Color::to_rgb`].
    #[inline]
    #[must_use]
    pub fn to_ansi16(self) -> Ansi16 {
        Ansi16::from(self.to_rgb())
    }

    /// Converts the color to the 256-color palette of terminals.
    ///
    /// # Returns
    /// The color of the palette that looks the closest to [`Color::to_rgb`].
    #[inline]
    #[must_use]
    pub fn to_ansi256(self) -> Ansi256 {
        Ansi256::from(self.to_rgb())
    }

    /// Formats the color as a hexadecimal string.
    ///
    /// # Returns
    /// The values of [`Color::to_rgb`] as `#rrggbb` in lowercase.
    #[must_use]
    pub fn to_hex_string(self) -> String {
        self.to_string()
    }

    /// Checks whether the color is too light for white text, so that black text is easier to read.
    ///
    /// # Returns
    /// `true` if white text on [`Color::to_rgb`] has a contrast ratio below 4.5, the minimum that
    /// [WCAG] sets for text.
    ///
    /// # Examples
    /// ```
    /// use auto_palette::next::{ImageRef, Palette};
    ///
    /// let image = ImageRef::from_rgb8(&[255, 255, 0], 1, 1)?;
    /// let palette = Palette::extract(image)?;
    ///
    /// let background = palette.swatches()[0].color();
    /// let text = if background.is_light() {
    ///     "black"
    /// } else {
    ///     "white"
    /// };
    /// assert_eq!(text, "black");
    /// # Ok::<(), auto_palette::next::Error>(())
    /// ```
    ///
    /// [WCAG]: https://www.w3.org/TR/WCAG22/#contrast-minimum
    #[must_use]
    pub fn is_light(self) -> bool {
        /// The minimum contrast ratio of WCAG for text.
        const MIN_CONTRAST: f64 = 4.5;

        let luminance = LinearRgb::from(self.to_rgb()).compute_luminance();
        let white_contrast = (1.0 + 0.05) / (luminance + 0.05);
        white_contrast < MIN_CONTRAST
    }

    /// Checks whether the color is dark enough for white text.
    ///
    /// # Returns
    /// `true` if [`Color::is_light`] is `false`.
    #[must_use]
    pub fn is_dark(self) -> bool {
        !self.is_light()
    }
}

/// Same as [`Color::to_hex_string`].
impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Rgb { r, g, b } = self.to_rgb();
        write!(f, "#{r:02x}{g:02x}{b:02x}")
    }
}

/// Serializes the color as the string of [`Color::to_hex_string`].
#[cfg(feature = "serde")]
impl serde::Serialize for Color {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.collect_str(self)
    }
}

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;
    use proptest::prelude::*;
    use rstest::rstest;
    #[cfg(feature = "serde")]
    use serde_test::{Token, assert_ser_tokens};

    use super::*;
    use crate::next::testing::color::{color, gray};

    #[test]
    fn test_eq_matches_colors_with_same_values() {
        // Arrange
        let first = color(0.5, 0.1, -0.1);
        let second = color(0.5, 0.1, -0.1);

        // Assert
        assert_eq!(first, second);
    }

    #[test]
    fn test_eq_distinguishes_colors_with_same_hex_string() {
        // Arrange
        let first = gray(0.5);
        let second = gray(0.5001);

        // Assert
        assert_eq!(first.to_hex_string(), second.to_hex_string());
        assert_ne!(first, second);
    }

    #[test]
    fn test_from_oklab_keeps_values() {
        // Arrange
        let oklab = Oklab::new(0.5, 0.1, -0.1);

        // Act
        let actual = Color::from_oklab(oklab);

        // Assert
        assert_eq!([actual.0.l, actual.0.a, actual.0.b], [0.5, 0.1, -0.1]);
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "a color needs finite OKLab values")]
    fn test_from_oklab_panics_on_value_not_finite() {
        // Arrange
        let oklab = Oklab::new(0.5, f64::NAN, 0.0);

        // Act
        let _ = Color::from_oklab(oklab);
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "a color needs finite OKLab values")]
    fn test_from_linear_rgb_panics_on_value_not_finite() {
        // Arrange
        let rgb = LinearRgb::new(f64::INFINITY, 0.0, 0.0);

        // Act
        let _ = Color::from_linear_rgb(rgb);
    }

    #[test]
    fn test_from_linear_rgb_converts_to_oklab() {
        // Arrange
        let rgb = LinearRgb::new(1.0, 0.0, 0.0);

        // Act
        let actual = Color::from_linear_rgb(rgb);

        // Assert
        let expected = Oklab::from(rgb);
        assert_eq!(
            [actual.0.l, actual.0.a, actual.0.b],
            [expected.l, expected.a, expected.b]
        );
    }

    #[test]
    fn test_to_oklab_keeps_values() {
        // Arrange
        let color = Color(Oklab::new(0.5, 0.1, -0.1));

        // Act
        let actual = color.to_oklab();

        // Assert
        assert_eq!([actual.l, actual.a, actual.b], [0.5, 0.1, -0.1]);
    }

    #[rstest]
    #[case::black(Rgb::new(0, 0, 0))]
    #[case::white(Rgb::new(255, 255, 255))]
    #[case::red(Rgb::new(255, 0, 0))]
    #[case::just_above_black(Rgb::new(0, 1, 0))]
    #[case::just_below_white(Rgb::new(255, 254, 255))]
    #[case::dark(Rgb::new(12, 34, 56))]
    #[case::light(Rgb::new(200, 150, 100))]
    fn test_from_rgb_to_rgb_round_trip(#[case] rgb: Rgb) {
        // Act
        let actual = Color::from_linear_rgb(LinearRgb::from(rgb)).to_rgb();

        // Assert
        assert_eq!(actual, rgb);
    }

    proptest! {
        #[test]
        fn test_from_rgb_to_rgb_round_trip_any_color([r, g, b] in any::<[u8; 3]>()) {
            // Arrange
            let rgb = Rgb::new(r, g, b);

            // Act
            let actual = Color::from_linear_rgb(LinearRgb::from(rgb)).to_rgb();

            // Assert
            prop_assert_eq!(actual, rgb);
        }
    }

    #[test]
    fn test_to_oklch() {
        // Arrange
        let color = gray(0.5);

        // Act
        let actual = color.to_oklch();

        // Assert
        let expected = Oklch::new(0.5, 0.0, Hue::from_degrees(0.0));
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_to_okhsv() {
        // Arrange
        let color = gray(0.5);

        // Act
        let actual = color.to_okhsv();

        // Assert
        assert_eq!(actual.s, 0.0);
        assert_abs_diff_eq!(actual.v, 0.421_140_562_6, epsilon = 1e-9);
    }

    #[test]
    fn test_to_rgb_maps_color_outside_gamut() {
        // Arrange
        let color = Color::from_oklab(Oklab::from(Oklch::new(0.7, 0.4, Hue::from_degrees(150.0))));

        // Act
        let actual = color.to_rgb();

        // Assert
        // Still a green.
        let expected = Rgb::new(0, 194, 72);
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_to_hsl() {
        // Arrange
        let color = Color::from_linear_rgb(LinearRgb::from(Rgb::new(0, 255, 0)));

        // Act
        let actual = color.to_hsl();

        // Assert
        let expected = Hsl::new(Hue::from_degrees(120.0), 1.0, 0.5);
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_to_hsl_without_hue_for_color_rounded_to_gray() {
        // Arrange
        let color = Color::from_oklab(Oklab::new(0.6, 0.0002, 0.0));

        // Act
        let actual = color.to_hsl();

        // Assert
        assert_eq!([actual.h.to_degrees(), actual.s], [0.0, 0.0]);
    }

    #[test]
    fn test_to_hsv() {
        // Arrange
        let color = Color::from_linear_rgb(LinearRgb::from(Rgb::new(0, 255, 0)));

        // Act
        let actual = color.to_hsv();

        // Assert
        let expected = Hsv::new(Hue::from_degrees(120.0), 1.0, 1.0);
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_to_hwb() {
        // Arrange
        let color = Color::from_linear_rgb(LinearRgb::from(Rgb::new(0, 255, 0)));

        // Act
        let actual = color.to_hwb();

        // Assert
        let expected = Hwb::new(Hue::from_degrees(120.0), 0.0, 0.0);
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_to_cmyk() {
        // Arrange
        let color = Color::from_linear_rgb(LinearRgb::from(Rgb::new(0, 255, 0)));

        // Act
        let actual = color.to_cmyk();

        // Assert
        let expected = Cmyk::new(1.0, 0.0, 1.0, 0.0);
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_to_lab() {
        // Arrange
        // The color `#7654cd` of CSS Color 4.
        let color = Color::from_linear_rgb(LinearRgb::from(Rgb::new(118, 84, 205)));

        // Act
        let actual = color.to_lab();

        // Assert
        assert_abs_diff_eq!(actual.l, 44.357_72, epsilon = 1e-4);
        assert_abs_diff_eq!(actual.a, 36.047_9, epsilon = 1e-4);
        assert_abs_diff_eq!(actual.b, -58.985_9, epsilon = 1e-4);
    }

    #[test]
    fn test_to_lch() {
        // Arrange
        // The color `#7654cd` of CSS Color 4.
        let color = Color::from_linear_rgb(LinearRgb::from(Rgb::new(118, 84, 205)));

        // Act
        let actual = color.to_lch();

        // Assert
        assert_abs_diff_eq!(actual.l, 44.357_72, epsilon = 1e-4);
        assert_abs_diff_eq!(actual.c, 69.128_78, epsilon = 1e-4);
        assert_abs_diff_eq!(actual.h.to_degrees(), 301.430_25, epsilon = 1e-4);
    }

    #[test]
    fn test_to_lch_without_hue_for_gray() {
        // Arrange
        let color = Color::from_linear_rgb(LinearRgb::from(Rgb::new(128, 128, 128)));

        // Act
        let actual = color.to_lch();

        // Assert
        assert_abs_diff_eq!(actual.l, 53.585_013, epsilon = 1e-4);
        assert_eq!([actual.c, actual.h.to_degrees()], [0.0, 0.0]);
    }

    #[test]
    fn test_to_xyz() {
        // Arrange
        // The color `#7654cd` of CSS Color 4.
        let color = Color::from_linear_rgb(LinearRgb::from(Rgb::new(118, 84, 205)));

        // Act
        let actual = color.to_xyz();

        // Assert
        assert_abs_diff_eq!(actual.x, 0.216_595, epsilon = 1e-6);
        assert_abs_diff_eq!(actual.y, 0.145_999, epsilon = 1e-6);
        assert_abs_diff_eq!(actual.z, 0.594_365, epsilon = 1e-6);
    }

    #[test]
    fn test_to_ansi16() {
        // Arrange
        let color = Color::from_linear_rgb(LinearRgb::from(Rgb::new(0, 255, 0)));

        // Act
        let actual = color.to_ansi16();

        // Assert
        assert_eq!(actual.foreground(), 92);
    }

    #[test]
    fn test_to_ansi256() {
        // Arrange
        let color = Color::from_linear_rgb(LinearRgb::from(Rgb::new(0, 255, 0)));

        // Act
        let actual = color.to_ansi256();

        // Assert
        assert_eq!(actual.code(), 46);
    }

    #[test]
    fn test_to_hex_string() {
        // Arrange
        let color = Color::from_linear_rgb(LinearRgb::from(Rgb::new(255, 0, 171)));

        // Act
        let actual = color.to_hex_string();

        // Assert
        assert_eq!(actual, "#ff00ab");
    }

    #[test]
    #[cfg(feature = "serde")]
    fn test_serialize() {
        // Arrange
        let color = Color::from_linear_rgb(LinearRgb::from(Rgb::new(255, 0, 171)));

        // Assert
        assert_ser_tokens(&color, &[Token::Str("#ff00ab")]);
    }

    #[rstest]
    #[case::white(Rgb::new(255, 255, 255), true)]
    #[case::yellow(Rgb::new(255, 255, 0), true)]
    #[case::darkest_light_gray(Rgb::new(119, 119, 119), true)]
    #[case::lightest_dark_gray(Rgb::new(118, 118, 118), false)]
    #[case::blue(Rgb::new(0, 0, 255), false)]
    #[case::black(Rgb::new(0, 0, 0), false)]
    fn test_is_light(#[case] rgb: Rgb, #[case] expected: bool) {
        // Arrange
        let color = Color::from_linear_rgb(LinearRgb::from(rgb));

        // Act
        let actual = color.is_light();

        // Assert
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case::white(Rgb::new(255, 255, 255), false)]
    #[case::black(Rgb::new(0, 0, 0), true)]
    fn test_is_dark(#[case] rgb: Rgb, #[case] expected: bool) {
        // Arrange
        let color = Color::from_linear_rgb(LinearRgb::from(rgb));

        // Act
        let actual = color.is_dark();

        // Assert
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_display() {
        // Arrange
        let color = Color::from_linear_rgb(LinearRgb::from(Rgb::new(255, 0, 171)));

        // Act
        let actual = color.to_string();

        // Assert
        assert_eq!(actual, "#ff00ab");
    }
}
