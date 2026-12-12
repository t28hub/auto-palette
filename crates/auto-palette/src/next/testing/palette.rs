use crate::next::{color::Color, image::Position, math::Vector, palette::Swatch};

/// Creates points on a line.
///
/// # Arguments
/// * `xs` - The position of each point on the line.
///
/// # Returns
/// The points, in the same order.
pub(crate) fn points_on_line(xs: &[f64]) -> Vec<Vector<3>> {
    xs.iter().map(|&x| Vector([x, 0.0, 0.0])).collect()
}

/// Creates a swatch of a color that covers `ratio` of the image.
///
/// # Arguments
/// * `color` - The color of the swatch.
/// * `ratio` - The ratio of the image that the swatch covers.
///
/// # Returns
/// The swatch of `color` at the top-left pixel.
pub(crate) fn swatch(color: Color, ratio: f64) -> Swatch {
    Swatch::new(color, Position::new(0, 0), ratio)
}
