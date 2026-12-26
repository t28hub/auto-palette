//! Work-in-progress API for auto-palette 1.0.0.
//!
//! Unstable: not covered by semver, and may change or be removed in any release.

mod builder;
mod color;
mod error;
mod extraction;
mod image;
mod math;
mod mood;
mod palette;
mod query;
mod segmentation;
mod selection;
mod swatch;
#[cfg(test)]
mod testing;

pub use builder::PaletteBuilder;
pub use color::{Color, Hsl, Okhsv, Oklab, Oklch, Rgb};
pub use error::{Error, ErrorKind};
pub use image::{ImageRef, PixelFormat, Position};
pub use mood::Mood;
pub use palette::Palette;
pub use query::SwatchQuery;
pub use segmentation::Segmentation;
pub use swatch::Swatch;
