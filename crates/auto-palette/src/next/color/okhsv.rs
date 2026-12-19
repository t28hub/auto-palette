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
    toe::{apply_toe, remove_toe},
};

/// A color in [Okhsv], OKLCh reshaped so that saturation and value span each hue's sRGB colors.
///
/// A color outside sRGB is first brought inside it, as [`Color::to_rgb`] does.
///
/// [Okhsv]: https://bottosson.github.io/posts/colorpicker/
#[derive(Debug, Clone, Copy, PartialEq)]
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

    // The polynomial of the channel that falls first and its row in `LinearRgb::from(Oklab)`.
    let (coefficients, row) = if -1.881_703_28 * a - 0.809_364_93 * b > 1.0 {
        (
            [
                1.190_862_77,
                1.765_767_28,
                0.596_626_41,
                0.755_151_97,
                0.567_712_45,
            ],
            [4.076_741_662_1, -3.307_711_591_3, 0.230_969_929_2],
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
            [-1.268_438_004_6, 2.609_757_401_1, -0.341_319_396_5],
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
            [-0.004_196_086_3, -0.703_418_614_7, 1.707_614_701_0],
        )
    };
    let [k0, k1, k2, k3, k4] = coefficients;
    let mut saturation = k0 + k1 * a + k2 * b + k3 * a * a + k4 * a * b;

    // The rates at which the cube roots of LMS change with the saturation.
    let slopes = [
        0.396_337_777_4 * a + 0.215_803_757_3 * b,
        -0.105_561_345_8 * a - 0.063_854_172_8 * b,
        -0.089_484_177_5 * a - 1.291_485_548_0 * b,
    ];
    for _ in 0..HALLEY_STEPS {
        let (mut f, mut f1, mut f2) = (0.0, 0.0, 0.0);
        for (weight, slope) in row.into_iter().zip(slopes) {
            let cube_root = 1.0 + saturation * slope;
            f += weight * cube_root * cube_root * cube_root;
            f1 += weight * 3.0 * slope * cube_root * cube_root;
            f2 += weight * 6.0 * slope * slope * cube_root;
        }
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
    use rstest::rstest;

    use super::*;
    use crate::{
        assert_approx_eq,
        next::{
            color::Rgb,
            testing::color::{BLACK, WHITE, color, gray},
        },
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
        assert_approx_eq!(actual.h, oklch.h, 1e-5);
        assert_approx_eq!(actual.s, 1.0, 1e-6);
        assert_approx_eq!(actual.v, 1.0, 1e-6);
    }

    #[test]
    fn test_from_oklch_blue_near_edge() {
        // Arrange
        // One step of Halley's method gives this blue a saturation of 1.005.
        let oklch = Color::from_linear_rgb(LinearRgb::from(Rgb::new(0x01, 0x39, 0xfb))).to_oklch();

        // Act
        let actual = Okhsv::from(oklch);

        // Assert
        assert_approx_eq!(actual.s, 0.993_496_509_4, 1e-9);
        assert_approx_eq!(actual.v, 0.984_389_056_7, 1e-9);
    }

    #[test]
    fn test_from_oklch_blue_where_estimate_misses() {
        // Arrange
        // Without the clamp, the saturation of this blue is 1.074.
        let oklch = Oklch::new(0.45, 0.311_819_008_5, 264.052_020_5);

        // Act
        let actual = Okhsv::from(oklch);

        // Assert
        assert_eq!(actual.s, 1.0);
        assert_approx_eq!(actual.v, 0.994_045_151_6, 1e-9);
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
        assert_approx_eq!(actual.v, expected, 1e-9);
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
    #[case::swatch(color(0.768_223, 0.105_683, 0.153_655), 0.981_150_939_8, 1.0)]
    #[case::far_outside(color(0.5, -0.136_808, 0.375_877), 1.0, 0.441_333_394_7)]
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
        assert_approx_eq!(actual.s, s, 1e-9);
        assert_approx_eq!(actual.v, v, 1e-9);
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
}
