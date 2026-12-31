// The Okhsv conversion is ported from ok_color.h (https://bottosson.github.io/misc/ok_color.h).
//
// Copyright (c) 2021 Björn Ottosson
//
// Permission is hereby granted, free of charge, to any person obtaining a copy of
// this software and associated documentation files (the "Software"), to deal in
// the Software without restriction, including without limitation the rights to
// use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies
// of the Software, and to permit persons to whom the Software is furnished to do
// so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.

use super::{
    Color,
    GamutMapping,
    LinearRgb,
    Oklab,
    Oklch,
    Srgb,
    linear_rgb::{compute_lms_cbrt, convert_lms},
    toe::{apply_toe, remove_toe},
};

/// A color in [Okhsv], OKLCh reshaped so that saturation and value span each hue's sRGB colors.
///
/// A color outside sRGB is first brought inside it, as [`Color::to_rgb`] does.
///
/// See [`Color`] for an example.
///
/// [Okhsv]: https://bottosson.github.io/posts/colorpicker/
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[non_exhaustive]
pub struct Okhsv {
    /// The hue in degrees, the same as in OKLCh.
    pub h: f64,
    /// The saturation, from 0.0 for a gray to 1.0 for the most vivid sRGB color of the hue.
    pub s: f64,
    /// The value, from 0.0 for black to 1.0 for white and the most vivid sRGB color of the hue.
    pub v: f64,
}

impl Okhsv {
    /// Creates a color in Okhsv from its hue, saturation, and value.
    ///
    /// # Arguments
    /// * `h` - The hue in degrees.
    /// * `s` - The saturation.
    /// * `v` - The value.
    ///
    /// # Returns
    /// An Okhsv color with the given `h`, `s`, and `v` values.
    #[inline]
    pub(crate) const fn new(h: f64, s: f64, v: f64) -> Self {
        Self { h, s, v }
    }
}

/// Converts as `srgb_to_okhsv` of ok_color.h, starting from OKLCh instead of sRGB.
impl From<Oklch> for Okhsv {
    fn from(oklch: Oklch) -> Self {
        /// The `S_0` of ok_color.h, which shapes how saturation grows with chroma.
        const S_0: f64 = 0.5;

        let Oklch { l, c, h } = bring_into_gamut(oklch);

        // The steps below divide by the lightness, so a zero or subnormal one overflows them.
        if l < f64::MIN_POSITIVE {
            return Self::new(h, 0.0, 0.0);
        }

        let (b, a) = h.to_radians().sin_cos();
        let (cusp_l, cusp_c) = find_cusp(a, b);
        let s_max = cusp_c / cusp_l;
        let t_max = cusp_c / (1.0 - cusp_l);
        let k = 1.0 - S_0 / s_max;

        // The color on the top edge of the triangle with the same saturation.
        let t = t_max / (c + l * t_max);
        let l_v = t * l;
        let c_v = t * c;

        // Undoes the scaling that fits the triangle to the toe and the curved top of the gamut.
        let l_vt = remove_toe(l_v);
        let c_vt = c_v * l_vt / l_v;
        let scale_l = find_gamut_scale(Oklab::new(l_vt, a * c_vt, b * c_vt));

        let v = apply_toe(l / scale_l) / l_v;
        let s = (S_0 + t_max) * c_v / (t_max * S_0 + t_max * k * c_v);

        // Roundoff and the estimated cusp can push s and v past 1.0.
        Self::new(h, s.clamp(0.0, 1.0), v.clamp(0.0, 1.0))
    }
}

/// Same as [`Color::to_okhsv`].
impl From<Color> for Okhsv {
    #[inline]
    fn from(color: Color) -> Self {
        color.to_okhsv()
    }
}

/// Brings a color outside the sRGB gamut inside it, as [`Color::to_rgb`] does.
///
/// # Arguments
/// * `oklch` - The color to bring inside.
///
/// # Returns
/// `oklch` itself if it is inside, or else the mapped color.
fn bring_into_gamut(oklch: Oklch) -> Oklch {
    let srgb = Srgb::from(LinearRgb::from(Oklab::from(oklch)));
    if srgb.is_in_gamut() {
        return oklch;
    }
    let mapped = GamutMapping::default().map(oklch);
    Oklch::from(Oklab::from(LinearRgb::from(mapped)))
}

/// Finds the most vivid sRGB color of a hue, as `find_cusp` of ok_color.h.
///
/// # Arguments
/// * `a` - The a axis of the hue direction, a unit vector.
/// * `b` - The b axis of the hue direction.
///
/// # Returns
/// The OKLab lightness and chroma of the color.
fn find_cusp(a: f64, b: f64) -> (f64, f64) {
    let saturation = find_max_saturation(a, b);
    let l = find_gamut_scale(Oklab::new(1.0, saturation * a, saturation * b));
    (l, l * saturation)
}

/// Finds the largest C/L of the sRGB colors of a hue, as `compute_max_saturation` of ok_color.h.
///
/// As ok_color.h notes, it misses for some blues, whose largest saturation jumps with the hue.
///
/// # Arguments
/// * `a` - The a axis of the hue direction, a unit vector.
/// * `b` - The b axis of the hue direction.
///
/// # Returns
/// The largest saturation.
fn find_max_saturation(a: f64, b: f64) -> f64 {
    /// The steps of Halley's method, more than ok_color.h's one that puts blues at s = 1.012.
    const HALLEY_STEPS: usize = 3;

    /// Reads one channel of a color.
    type Channel = fn(LinearRgb) -> f64;

    // The channel that falls below 0.0 first and the polynomial that estimates where it does.
    let (coefficients, channel): (_, Channel) = if -1.881_703_28 * a - 0.809_364_93 * b > 1.0 {
        (
            [
                1.190_862_77,
                1.765_767_28,
                0.596_626_41,
                0.755_151_97,
                0.567_712_45,
            ],
            |rgb| rgb.r,
        )
    } else if 1.814_441_04 * a - 1.194_452_76 * b > 1.0 {
        (
            [
                0.739_565_15,
                -0.459_544_04,
                0.082_854_27,
                0.125_410_70,
                0.145_032_04,
            ],
            |rgb| rgb.g,
        )
    } else {
        (
            [
                1.357_336_52,
                -0.009_157_99,
                -1.151_302_10,
                -0.505_596_06,
                0.006_921_67,
            ],
            |rgb| rgb.b,
        )
    };
    let [k0, k1, k2, k3, k4] = coefficients;
    let mut saturation = k0 + k1 * a + k2 * b + k3 * a * a + k4 * a * b;

    // The rates at which the cube roots of LMS change with the saturation.
    let [k_l, k_m, k_s] = compute_lms_cbrt(Oklab::new(0.0, a, b));
    for _ in 0..HALLEY_STEPS {
        let [l, m, s] = compute_lms_cbrt(Oklab::new(1.0, saturation * a, saturation * b));

        // The value of the channel and its first and second derivatives.
        let f = channel(convert_lms([l * l * l, m * m * m, s * s * s]));
        let f1 = 3.0 * channel(convert_lms([k_l * l * l, k_m * m * m, k_s * s * s]));
        let f2 = 6.0 * channel(convert_lms([k_l * k_l * l, k_m * k_m * m, k_s * k_s * s]));
        saturation -= f * f1 / (f1 * f1 - 0.5 * f * f2);
    }
    saturation
}

/// Finds the factor that scales an OKLab color onto the top of the sRGB gamut.
///
/// Scaling L, a, and b scales linear sRGB by its cube, so the largest channel becomes 1.0.
///
/// # Arguments
/// * `oklab` - The color to scale.
///
/// # Returns
/// The factor for L, a, and b.
fn find_gamut_scale(oklab: Oklab) -> f64 {
    let rgb = LinearRgb::from(oklab);
    let max_channel = rgb.r.max(rgb.g).max(rgb.b).max(0.0);
    (1.0 / max_channel).cbrt()
}

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;
    use proptest::prelude::*;
    use rstest::rstest;
    #[cfg(feature = "serde")]
    use serde_test::{Token, assert_ser_tokens};

    use super::*;
    use crate::next::{
        color::Rgb,
        testing::color::{BLACK, WHITE, color, gray},
    };

    #[rstest]
    #[case::red(LinearRgb::new(1.0, 0.0, 0.0))]
    #[case::yellow(LinearRgb::new(1.0, 1.0, 0.0))]
    #[case::green(LinearRgb::new(0.0, 1.0, 0.0))]
    #[case::cyan(LinearRgb::new(0.0, 1.0, 1.0))]
    #[case::blue(LinearRgb::new(0.0, 0.0, 1.0))]
    #[case::magenta(LinearRgb::new(1.0, 0.0, 1.0))]
    fn test_from_oklch_most_vivid_color(#[case] rgb: LinearRgb) {
        // Arrange
        let oklch = Color::from_linear_rgb(rgb).to_oklch();

        // Act
        let actual = Okhsv::from(oklch);

        // Assert
        assert_abs_diff_eq!(actual.h, oklch.h, epsilon = 1e-5);
        assert_abs_diff_eq!(actual.s, 1.0, epsilon = 1e-12);
        assert_abs_diff_eq!(actual.v, 1.0, epsilon = 1e-12);
    }

    #[rstest]
    #[case::green(Rgb::new(0, 128, 0), 1.0, 0.527_036_908_3)]
    #[case::indigo(Rgb::new(75, 0, 130), 1.0, 0.503_341_804_3)]
    #[case::violet(Rgb::new(238, 130, 238), 0.604_872_539_0, 0.938_953_087_5)]
    fn test_from_oklch_named_color(#[case] rgb: Rgb, #[case] s: f64, #[case] v: f64) {
        // Arrange
        let oklch = Color::from_linear_rgb(LinearRgb::from(rgb)).to_oklch();

        // Act
        let actual = Okhsv::from(oklch);

        // Assert
        assert_abs_diff_eq!(actual.s, s, epsilon = 1e-9);
        assert_abs_diff_eq!(actual.v, v, epsilon = 1e-9);
    }

    #[test]
    fn test_from_oklch_blue_near_edge() {
        // Arrange
        // One step of Halley's method gives this blue a saturation of 1.005.
        let oklch = Color::from_linear_rgb(LinearRgb::from(Rgb::new(1, 57, 251))).to_oklch();

        // Act
        let actual = Okhsv::from(oklch);

        // Assert
        assert_abs_diff_eq!(actual.s, 0.993_496_586_3, epsilon = 1e-9);
        assert_abs_diff_eq!(actual.v, 0.984_389_095_2, epsilon = 1e-9);
    }

    #[test]
    fn test_from_oklch_blue_where_estimate_misses() {
        // Arrange
        // Without the clamp, the saturation of this blue is 1.000_000_000_6.
        let oklch = Color::from_linear_rgb(LinearRgb::from(Rgb::new(0, 30, 157))).to_oklch();

        // Act
        let actual = Okhsv::from(oklch);

        // Assert
        assert_eq!(actual.s, 1.0);
        assert_abs_diff_eq!(actual.v, 0.605_354_817_9, epsilon = 1e-9);
    }

    #[rstest]
    #[case::black(BLACK, 0.0)]
    #[case::gray(gray(0.5), 0.421_140_562_6)]
    #[case::white(WHITE, 1.0)]
    fn test_from_oklch_gray(#[case] color: Color, #[case] expected: f64) {
        // Arrange
        let oklch = color.to_oklch();

        // Act
        let actual = Okhsv::from(oklch);

        // Assert
        assert_eq!(actual.s, 0.0);
        assert_abs_diff_eq!(actual.v, expected, epsilon = 1e-9);
    }

    #[test]
    fn test_from_oklch_subnormal_lightness() {
        // Arrange
        let oklch = Oklch::new(1e-310, 0.0, 0.0);

        // Act
        let actual = Okhsv::from(oklch);

        // Assert
        assert_eq!(actual.s, 0.0);
        assert_eq!(actual.v, 0.0);
    }

    #[rstest]
    #[case::swatch(color(0.768_223, 0.105_683, 0.153_655), 0.981_150_688_3, 1.0)]
    #[case::far_outside(color(0.5, -0.136_808, 0.375_877), 1.0, 0.441_333_383_0)]
    fn test_from_oklch_brings_color_inside_gamut(
        #[case] color: Color,
        #[case] s: f64,
        #[case] v: f64,
    ) {
        // Arrange
        let oklch = color.to_oklch();

        // Act
        let actual = Okhsv::from(oklch);

        // Assert
        assert_abs_diff_eq!(actual.s, s, epsilon = 1e-9);
        assert_abs_diff_eq!(actual.v, v, epsilon = 1e-9);
    }

    /// Generates colors, both of 8-bit sRGB and in or around its gamut.
    fn any_color() -> impl Strategy<Value = Color> {
        let srgb = any::<[u8; 3]>()
            .prop_map(|[r, g, b]| Color::from_linear_rgb(LinearRgb::from(Rgb::new(r, g, b))));
        let oklab = (0.0..=1.0, -0.4..=0.4, -0.4..=0.4).prop_map(|(l, a, b)| color(l, a, b));
        prop_oneof![srgb, oklab]
    }

    proptest! {
        #[test]
        fn test_from_oklch_keeps_components_in_range(color in any_color()) {
            // Arrange
            let oklch = color.to_oklch();

            // Act
            let actual = Okhsv::from(oklch);

            // Assert
            prop_assert!((0.0..360.0).contains(&actual.h), "h: {}", actual.h);
            prop_assert!((0.0..=1.0).contains(&actual.s), "s: {}", actual.s);
            prop_assert!((0.0..=1.0).contains(&actual.v), "v: {}", actual.v);
        }
    }

    #[test]
    fn test_from_color() {
        // Arrange
        let color = Color::from_linear_rgb(LinearRgb::new(0.2, 0.4, 0.6));

        // Act
        let actual = Okhsv::from(color);

        // Assert
        assert_eq!(actual, color.to_okhsv());
    }

    #[test]
    #[cfg(feature = "serde")]
    fn test_serialize() {
        // Arrange
        let okhsv = Okhsv::new(120.0, 0.75, 0.25);

        // Assert
        assert_ser_tokens(
            &okhsv,
            &[
                Token::Struct {
                    name: "Okhsv",
                    len: 3,
                },
                Token::Str("h"),
                Token::F64(120.0),
                Token::Str("s"),
                Token::F64(0.75),
                Token::Str("v"),
                Token::F64(0.25),
                Token::StructEnd,
            ],
        );
    }
}
