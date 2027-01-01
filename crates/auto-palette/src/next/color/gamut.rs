use super::{DeltaE, LinearRgb, Oklab, Oklch, Srgb};

/// A method that brings a color outside the sRGB gamut inside it.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) enum GamutMapping {
    /// Lowers the chroma at the same lightness and hue, as in
    /// [CSS Color 4](https://www.w3.org/TR/css-color-4/#binsearch).
    #[default]
    Css,
}

impl GamutMapping {
    /// Maps a color into the sRGB gamut.
    ///
    /// # Arguments
    /// * `origin` - The color to map.
    ///
    /// # Returns
    /// The color inside the sRGB gamut, unchanged if it is already inside.
    pub(crate) fn map(self, origin: Oklch) -> Srgb {
        match self {
            Self::Css => map_like_css(origin),
        }
    }
}

/// Searches for the largest chroma whose clipped color is just within one just noticeable
/// difference, keeping the lightness and hue.
///
/// From the CSS gamut mapping algorithm of
/// [CSS Color 4](https://www.w3.org/TR/css-color-4/#binsearch), with the search starting at
/// most from a chroma beyond sRGB.
///
/// # Arguments
/// * `origin` - The color to map.
///
/// # Returns
/// The color inside the sRGB gamut, unchanged if it is already inside.
fn map_like_css(origin: Oklch) -> Srgb {
    /// The just noticeable difference in ΔEOK.
    const JND: f64 = 0.02;
    /// The precision of the search over chroma.
    const EPSILON: f64 = 0.0001;
    /// A chroma above every sRGB color, so that the search ends even for an infinite or NaN chroma.
    const MAX_CHROMA: f64 = 1.0;

    if origin.l >= 1.0 {
        return Srgb::new(1.0, 1.0, 1.0);
    }
    if origin.l <= 0.0 {
        return Srgb::new(0.0, 0.0, 0.0);
    }
    let oklab = Oklab::from(origin);
    let srgb = convert_to_srgb(oklab);
    if srgb.is_in_gamut() {
        return srgb;
    }

    let mut current = origin;
    let mut clipped = srgb.clamp();
    if difference_between(clipped, oklab) < JND {
        return clipped;
    }
    let mut min = 0.0;
    // `min` ignores NaN.
    let mut max = origin.c.min(MAX_CHROMA);
    let mut min_in_gamut = true;
    while max - min > EPSILON {
        let chroma = (min + max) / 2.0;
        current.c = chroma;
        let oklab = Oklab::from(current);
        let srgb = convert_to_srgb(oklab);
        if min_in_gamut && srgb.is_in_gamut() {
            min = chroma;
            continue;
        }
        clipped = srgb.clamp();
        let difference = difference_between(clipped, oklab);
        if difference < JND {
            if JND - difference < EPSILON {
                return clipped;
            }
            min_in_gamut = false;
            min = chroma;
        } else {
            max = chroma;
        }
    }
    clipped
}

/// Converts a color in OKLab to gamma-encoded sRGB, outside the gamut if it does not fit.
///
/// # Arguments
/// * `oklab` - The color in OKLab.
///
/// # Returns
/// The color in sRGB.
fn convert_to_srgb(oklab: Oklab) -> Srgb {
    let linear = LinearRgb::from(oklab);
    Srgb::from(linear)
}

/// Measures the ΔEOK between a clipped color and the color it was clipped from.
///
/// # Arguments
/// * `clipped` - The clipped color in sRGB.
/// * `unclipped` - The color before clipping in OKLab.
///
/// # Returns
/// The ΔEOK between the two colors.
fn difference_between(clipped: Srgb, unclipped: Oklab) -> f64 {
    let reference = Oklab::from(LinearRgb::from(clipped));
    DeltaE::Ok.difference_oklab(reference, unclipped)
}

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;
    use rstest::rstest;

    use super::*;
    use crate::next::color::{Color, Hue};

    /// A green far outside the sRGB gamut.
    const FAR_OUTSIDE: Oklch = Oklch::new(0.7, 0.4, Hue::from_degrees(150.0));

    /// A blue so dark that the search runs out of precision before it returns.
    const VERY_DARK: Oklch = Oklch::new(0.01, 0.1, Hue::from_degrees(225.0));

    /// Converts a color in sRGB to OKLCh.
    fn to_oklch(srgb: Srgb) -> Oklch {
        Color::from_linear_rgb(LinearRgb::from(srgb)).to_oklch()
    }

    #[test]
    fn test_map_keeps_color_inside_gamut() {
        // Arrange
        let srgb = Srgb::new(0.2, 0.4, 0.6);
        let origin = to_oklch(srgb);

        // Act
        let actual = GamutMapping::Css.map(origin);

        // Assert
        assert_abs_diff_eq!(actual.r, 0.2, epsilon = 1e-6);
        assert_abs_diff_eq!(actual.g, 0.4, epsilon = 1e-6);
        assert_abs_diff_eq!(actual.b, 0.6, epsilon = 1e-6);
    }

    #[test]
    fn test_map_white_above_lightness() {
        // Arrange
        let origin = Oklch::new(1.2, 0.1, Hue::from_degrees(30.0));

        // Act
        let actual = GamutMapping::Css.map(origin);

        // Assert
        assert_eq!(actual, Srgb::new(1.0, 1.0, 1.0));
    }

    #[test]
    fn test_map_black_below_lightness() {
        // Arrange
        let origin = Oklch::new(-0.1, 0.1, Hue::from_degrees(30.0));

        // Act
        let actual = GamutMapping::Css.map(origin);

        // Assert
        assert_eq!(actual, Srgb::new(0.0, 0.0, 0.0));
    }

    #[rstest]
    #[case::infinite(f64::INFINITY)]
    #[case::nan(f64::NAN)]
    fn test_map_chroma_not_finite(#[case] chroma: f64) {
        // Arrange
        let origin = Oklch::new(0.5, chroma, Hue::from_degrees(30.0));

        // Act
        let actual = GamutMapping::Css.map(origin);

        // Assert
        assert!(actual.is_in_gamut());
    }

    #[rstest]
    #[case::far_outside(FAR_OUTSIDE)]
    #[case::very_dark(VERY_DARK)]
    fn test_map_returns_color_inside_gamut(#[case] origin: Oklch) {
        // Act
        let actual = GamutMapping::Css.map(origin);

        // Assert
        assert!(actual.is_in_gamut());
    }

    #[rstest]
    #[case::far_outside(FAR_OUTSIDE)]
    #[case::very_dark(VERY_DARK)]
    fn test_map_keeps_lightness_and_hue(#[case] origin: Oklch) {
        // Act
        let actual = GamutMapping::Css.map(origin);

        // Assert: within one just noticeable difference of its chroma at the origin lightness and hue.
        let chroma = to_oklch(actual).c;
        let mapped = Color::from_linear_rgb(LinearRgb::from(actual));
        let expected = Color::from_oklab(Oklab::from(Oklch::new(origin.l, chroma, origin.h)));
        assert_abs_diff_eq!(DeltaE::Ok.difference(mapped, expected), 0.0, epsilon = 0.02);
    }

    #[test]
    fn test_map_keeps_more_chroma_than_gray() {
        // Act
        let actual = GamutMapping::Css.map(FAR_OUTSIDE);

        // Assert
        assert_abs_diff_eq!(to_oklch(actual).c, 0.210_391, epsilon = 1e-6);
    }
}
