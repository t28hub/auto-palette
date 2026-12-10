use crate::next::{
    color::{Color, Oklab},
    math::Vector,
    palette::Swatch,
};

/// Creates points on a line.
///
/// # Arguments
/// * `xs` - The position of each point on the line.
///
/// # Returns
/// The points, in the same order.
pub(crate) fn points_at(xs: &[f64]) -> Vec<Vector<3>> {
    xs.iter().map(|&x| Vector([x, 0.0, 0.0])).collect()
}

/// Creates swatches and their saliencies from colors.
///
/// # Arguments
/// * `colors` - Each color as (l, a, b, ratio, saliency), with l, a, and b in OKLab.
///
/// # Returns
/// The swatches and the saliency of each, in the same order.
pub(crate) fn swatches_of(colors: &[(f64, f64, f64, f64, f64)]) -> (Vec<Swatch>, Vec<f64>) {
    let mut swatches = Vec::with_capacity(colors.len());
    let mut saliencies = Vec::with_capacity(colors.len());
    for &(l, a, b, ratio, saliency) in colors {
        let color = Color::from_oklab(Oklab::new(l, a, b));
        swatches.push(Swatch::new(color, (0, 0), ratio));
        saliencies.push(saliency);
    }
    (swatches, saliencies)
}
