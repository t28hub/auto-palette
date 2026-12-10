//! Work-in-progress API for auto-palette 1.0.0.
//!
//! Unstable: not covered by semver, and may change or be removed in any release.

mod candidate;
mod color;
mod error;
mod extraction;
mod image;
mod math;
mod palette;
#[cfg(test)]
mod testing;

pub use color::{Color, Oklab, Oklch, Rgb};
pub use error::{Error, ErrorKind};
pub use image::{ImageRef, PixelFormat};
pub use palette::{Palette, PaletteBuilder, Swatch, SwatchQuery};
