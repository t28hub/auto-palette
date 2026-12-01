#![cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "used by Extraction::palette, which is not implemented yet"
    )
)]

mod objective;
mod search;
mod selection;

use crate::next::color::Color;

/// A color of a palette, with how much of the image it stands for.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Swatch {
    /// The color.
    color: Color,
    /// The share of the image that the color stands for, from 0.0 to 1.0.
    ratio: f64,
}
