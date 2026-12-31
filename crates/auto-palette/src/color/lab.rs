use std::{fmt::Display, marker::PhantomData};

use num_traits::clamp;
#[cfg(feature = "wasm")]
use serde::{Deserialize, Serialize};

use crate::{
    color::{D65, LCHab, XYZ, white_point::WhitePoint},
    math::{FloatNumber, denormalize, normalize},
};

/// The CIE L*a*b* color representation.
///
/// See the following for more details:
/// [CIELAB color space - Wikipedia](https://en.wikipedia.org/wiki/CIELAB_color_space)
///
/// # Type Parameters
/// * `T` - The floating point type.
/// * `W` - The white point type.
///
/// # Fields
/// * `l` - The L component.
/// * `a` - The a component.
/// * `b` - The b component.
///
/// # Examples
/// ```
/// use auto_palette::color::{D65, LCHab, Lab, XYZ};
///
/// let xyz = XYZ::new(0.3576, 0.7152, 0.1192);
/// let lab = Lab::<_>::from(&xyz);
/// assert_eq!(format!("{}", lab), "Lab(87.74, -86.18, 83.18)");
///
/// let lchab: LCHab<_> = (&lab).into();
/// assert_eq!(format!("{}", lchab), "LCH(ab)(87.74, 119.78, 136.02)");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "wasm", derive(Serialize, Deserialize))]
pub struct Lab<T = f64, W = D65>
where
    T: FloatNumber,
    W: WhitePoint,
{
    pub l: T,
    pub a: T,
    pub b: T,
    #[cfg_attr(feature = "wasm", serde(skip))]
    _marker: PhantomData<W>,
}

impl<T, W> Lab<T, W>
where
    T: FloatNumber,
    W: WhitePoint,
{
    /// Creates a new `Lab` instance.
    ///
    /// # Arguments
    /// * `l` - The L component.
    /// * `a` - The a component.
    /// * `b` - The b component.
    ///
    /// # Returns
    /// A new `Lab` instance.
    #[must_use]
    pub fn new(l: T, a: T, b: T) -> Self {
        Self {
            l: clamp(l, Lab::<T, W>::min_l(), Lab::<T, W>::max_l()),
            a: clamp(a, Lab::<T, W>::min_a(), Lab::<T, W>::max_a()),
            b: clamp(b, Lab::<T, W>::min_b(), Lab::<T, W>::max_b()),
            _marker: PhantomData,
        }
    }

    /// Returns the minimum value of the L component.
    ///
    /// # Type Parameters
    /// * `T` - The floating point type.
    ///
    /// # Returns
    /// The minimum value of the L component.
    #[inline]
    #[must_use]
    pub(crate) fn min_l() -> T {
        T::zero()
    }

    /// Returns the maximum value of the L component.
    ///
    /// # Type Parameters
    /// * `T` - The floating point type.
    ///
    /// # Returns
    /// The maximum value of the L component.
    #[inline]
    #[must_use]
    pub(crate) fn max_l() -> T {
        T::from_f32(100.0)
    }

    /// Returns the minimum value of the a component.
    ///
    /// # Type Parameters
    /// * `T` - The floating point type.
    ///
    /// # Returns
    /// The minimum value of the a component.
    #[inline]
    #[must_use]
    pub(crate) fn min_a() -> T {
        T::from_f32(-128.0)
    }

    /// Returns the maximum value of the a component.
    ///
    /// # Type Parameters
    /// * `T` - The floating point type.
    ///
    /// # Returns
    /// The maximum value of the a component.
    #[inline]
    #[must_use]
    pub(crate) fn max_a() -> T {
        T::from_f32(127.0)
    }

    /// Returns the minimum value of the b component.
    ///
    /// # Type Parameters
    /// * `T` - The floating point type.
    ///
    /// # Returns
    /// The minimum value of the b component.
    #[inline]
    #[must_use]
    pub(crate) fn min_b() -> T {
        T::from_f32(-128.0)
    }

    /// Returns the maximum value of the b component.
    ///
    /// # Type Parameters
    /// * `T` - The floating point type.
    ///
    /// # Returns
    /// The maximum value of the b component.
    #[inline]
    #[must_use]
    pub(crate) fn max_b() -> T {
        T::from_f32(127.0)
    }

    /// Normalizes the L component to the range of [0, 1].
    ///
    /// # Arguments
    /// * `l` - The L component to normalize.
    ///
    /// # Returns
    /// The normalized L component in the range of [0, 1].
    #[inline(always)]
    #[must_use]
    pub(crate) fn normalize_l(l: T) -> T {
        normalize(l, Lab::<T, W>::min_l(), Lab::<T, W>::max_l())
    }

    /// Denormalizes the L component from the range of [0, 1] to the original range.
    ///
    /// # Arguments
    /// * `l` - The normalized L component to denormalize.
    ///
    /// # Returns
    /// The denormalized L component in the original range.
    #[inline(always)]
    #[must_use]
    pub(crate) fn denormalize_l(l: T) -> T {
        denormalize(l, Lab::<T, W>::min_l(), Lab::<T, W>::max_l())
    }

    /// Normalizes the a component to the range of [0, 1].
    ///
    /// # Arguments
    /// * `a` - The a component to normalize.
    ///
    /// # Returns
    /// The normalized a component in the range of [0, 1].
    #[inline(always)]
    #[must_use]
    pub(crate) fn normalize_a(a: T) -> T {
        normalize(a, Lab::<T, W>::min_a(), Lab::<T, W>::max_a())
    }

    /// Denormalizes the a component from the range of [0, 1] to the original range.
    ///
    /// # Arguments
    /// * `a` - The normalized a component to denormalize.
    ///
    /// # Returns
    /// The denormalized a component in the original range.
    #[inline(always)]
    #[must_use]
    pub(crate) fn denormalize_a(a: T) -> T {
        denormalize(a, Lab::<T, W>::min_a(), Lab::<T, W>::max_a())
    }

    /// Normalizes the b component to the range of [0, 1].
    ///
    /// # Arguments
    /// * `b` - The b component to normalize.
    ///
    /// # Returns
    /// The normalized b component in the range of [0, 1].
    #[inline(always)]
    #[must_use]
    pub(crate) fn normalize_b(b: T) -> T {
        normalize(b, Lab::<T, W>::min_b(), Lab::<T, W>::max_b())
    }

    /// Denormalizes the b component from the range of [0, 1] to the original range.
    ///
    /// # Arguments
    /// * `b` - The normalized b component to denormalize.
    ///
    /// # Returns
    /// The denormalized b component in the original range.
    #[inline(always)]
    #[must_use]
    pub(crate) fn denormalize_b(b: T) -> T {
        denormalize(b, Lab::<T, W>::min_b(), Lab::<T, W>::max_b())
    }
}

impl<T> Display for Lab<T>
where
    T: FloatNumber,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Lab({:.2}, {:.2}, {:.2})", self.l, self.a, self.b)
    }
}

impl<T, W> From<&XYZ<T>> for Lab<T, W>
where
    T: FloatNumber,
    W: WhitePoint,
{
    fn from(xyz: &XYZ<T>) -> Self {
        let (l, a, b) = xyz_to_lab::<T, W>(xyz.x, xyz.y, xyz.z);
        Lab::new(l, a, b)
    }
}

impl<T, W> From<&LCHab<T, W>> for Lab<T, W>
where
    T: FloatNumber,
    W: WhitePoint,
{
    fn from(lch: &LCHab<T, W>) -> Self {
        // This implementation is based on the formulae from the following sources:
        // http://www.brucelindbloom.com/index.html?Eqn_Lab_to_LCH.html
        let l = lch.l;
        let c = lch.c;
        let h = lch.h.to_radians();
        let a = c * h.cos();
        let b = c * h.sin();
        Lab::new(l, a, b)
    }
}

/// Converts the CIE XYZ color space to the CIE L*a*b* color space.
///
/// # Type Parameters
/// * `T` - The floating point type.
/// * `W` - The white point type.
///
/// # Arguments
/// * `x` - The X component of the XYZ color.
/// * `y` - The Y component of the XYZ color.
/// * `z` - The Z component of the XYZ color.
///
/// # Returns
/// The L*a*b* color space representation of the XYZ color. The tuple contains the L, a, and b components.
#[inline(always)]
#[must_use]
pub fn xyz_to_lab<T, W>(x: T, y: T, z: T) -> (T, T, T)
where
    T: FloatNumber,
    W: WhitePoint,
{
    let epsilon = T::from_f64(6.0 / 29.0).powi(3);
    let kappa = T::from_f64(841.0 / 108.0); // ((29.0 / 6.0) ^ 2) / 3.0
    let delta = T::from_f64(4.0 / 29.0);

    let f = |t: T| -> T {
        if t > epsilon {
            t.cbrt()
        } else {
            kappa * t + delta
        }
    };

    let fx = f(x / W::x());
    let fy = f(y / W::y());
    let fz = f(z / W::z());

    let l = T::from_f32(116.0) * fy - T::from_f32(16.0);
    let a = T::from_f32(500.0) * (fx - fy);
    let b = T::from_f32(200.0) * (fy - fz);
    (
        clamp(l, Lab::<T, W>::min_l(), Lab::<T, W>::max_l()),
        clamp(a, Lab::<T, W>::min_a(), Lab::<T, W>::max_a()),
        clamp(b, Lab::<T, W>::min_b(), Lab::<T, W>::max_b()),
    )
}

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;
    use rstest::rstest;
    #[cfg(feature = "wasm")]
    use serde_test::{Token, assert_de_tokens, assert_ser_tokens};

    use super::*;
    use crate::color::white_point::D65;

    #[test]
    fn test_new() {
        // Act
        let actual = Lab::<_>::new(53.2437, 80.09315, 67.2388);

        // Assert
        assert_eq!(actual.l, 53.2437);
        assert_eq!(actual.a, 80.09315);
        assert_eq!(actual.b, 67.2388);
    }

    #[test]
    #[cfg(feature = "wasm")]
    fn test_serialize() {
        // Act
        let lab = Lab::<_>::new(53.2437, 80.09315, 67.2388);

        // Assert
        assert_ser_tokens(
            &lab,
            &[
                Token::Struct {
                    name: "Lab",
                    len: 3,
                },
                Token::Str("l"),
                Token::F64(53.2437),
                Token::Str("a"),
                Token::F64(80.09315),
                Token::Str("b"),
                Token::F64(67.2388),
                Token::StructEnd,
            ],
        );
    }

    #[test]
    #[cfg(feature = "wasm")]
    fn test_deserialize() {
        // Act
        let lab = Lab::<_>::new(66.48, -29.16, 20.62);

        // Assert
        assert_de_tokens(
            &lab,
            &[
                Token::Struct {
                    name: "Lab",
                    len: 3,
                },
                Token::Str("l"),
                Token::F64(66.48),
                Token::Str("a"),
                Token::F64(-29.16),
                Token::Str("b"),
                Token::F64(20.62),
                Token::StructEnd,
            ],
        );
    }

    #[test]
    fn test_fmt() {
        // Act
        let lab = Lab::<_>::new(53.2437, 80.09315, 67.2388);
        let actual = format!("{}", lab);

        // Assert
        assert_eq!(actual, "Lab(53.24, 80.09, 67.24)");
    }

    #[test]
    fn test_from_xyz() {
        // Act
        let xyz: XYZ<f64> = XYZ::new(0.3576, 0.7152, 0.1192);
        let actual: Lab<f64> = Lab::<_>::from(&xyz);

        // Assert
        assert_abs_diff_eq!(actual.l, 87.737033, epsilon = 1e-6);
        assert_abs_diff_eq!(actual.a, -86.184636, epsilon = 1e-6);
        assert_abs_diff_eq!(actual.b, 83.181164, epsilon = 1e-6);
    }

    #[test]
    fn test_from_lchab() {
        // Act
        let lchab: LCHab<f64> = LCHab::new(54.617, 92.151, 27.756);
        let actual = Lab::from(&lchab);

        // Assert
        assert_abs_diff_eq!(actual.l, 54.617, epsilon = 1e-6);
        assert_abs_diff_eq!(actual.a, 81.548002, epsilon = 1e-6);
        assert_abs_diff_eq!(actual.b, 42.915383, epsilon = 1e-6);
    }

    #[rstest]
    #[case::black((0.0, 0.0, 0.0), (0.0, 0.0, 0.0))]
    #[case::white((0.9505, 1.0000, 1.0886), (100.0, 0.0052, 0.0141))]
    #[case::red((0.4125, 0.2127, 0.0193), (53.2437, 80.09315, 67.2388))]
    #[case::green((0.3576, 0.7152, 0.1192), (87.7376, - 86.1846, 83.1813))]
    #[case::blue((0.1804, 0.0722, 0.9502), (32.3026, 79.1436, - 107.8436))]
    #[case::cyan((0.53802, 0.7873, 1.0698), (91.1120, - 48.0806, - 14.1521))]
    #[case::magenta((0.5928, 0.2848, 0.9699), (60.3199, 98.2302, - 60.8496))]
    #[case::yellow((0.7700, 0.9278, 0.1385), (97.1382, - 21.5551, 94.4825))]
    fn test_xyz_to_lab(#[case] xyz: (f32, f32, f32), #[case] lab: (f32, f32, f32)) {
        // Act
        let (l, a, b) = xyz_to_lab::<f32, D65>(xyz.0, xyz.1, xyz.2);

        // Assert
        assert_abs_diff_eq!(l, lab.0, epsilon = 1e-3);
        assert_abs_diff_eq!(a, lab.1, epsilon = 1e-3);
        assert_abs_diff_eq!(b, lab.2, epsilon = 1e-3);
    }
}
