use crate::next::color::{Color, Oklab};

/// Black.
pub(crate) const BLACK: Color = gray(0.0);

/// White.
pub(crate) const WHITE: Color = gray(1.0);

/// Creates a gray.
///
/// # Arguments
/// * `l` - The lightness of the gray in OKLab, from 0.0 to 1.0.
///
/// # Returns
/// The gray with lightness `l`.
pub(crate) const fn gray(l: f64) -> Color {
    color(l, 0.0, 0.0)
}

/// Creates a gradient from black to white.
///
/// # Returns
/// `N` grays of evenly spaced lightness, from black to white.
pub(crate) fn gradient<const N: usize>() -> [Color; N] {
    std::array::from_fn(|index| gray(index as f64 / (N - 1) as f64))
}

/// Creates a color from its OKLab values.
///
/// # Arguments
/// * `l` - The lightness.
/// * `a` - The green-red value.
/// * `b` - The blue-yellow value.
///
/// # Returns
/// The color with the given OKLab values.
pub(crate) const fn color(l: f64, a: f64, b: f64) -> Color {
    Color::from_oklab(Oklab::new(l, a, b))
}
