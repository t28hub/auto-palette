//! Work-in-progress API for auto-palette 1.0.0.
//!
//! Unstable: not covered by semver, and may change or be removed in any release.
//!
//! # Examples
//! ```
//! use auto_palette::next::{ImageRef, Palette};
//!
//! let pixels = [
//!     255, 0, 0, // Red
//!     255, 0, 0, // Red
//!     255, 0, 0, // Red
//!     0, 0, 255, // Blue
//! ];
//! let image = ImageRef::from_rgb8(&pixels, 4, 1)?;
//! let palette = Palette::extract(image)?;
//!
//! for swatch in palette.select_swatches(6) {
//!     println!("{}: {:.0}%", swatch.color(), swatch.ratio() * 100.0);
//! }
//! # Ok::<(), auto_palette::next::Error>(())
//! ```

#![warn(
    missing_debug_implementations,
    missing_docs,
    unnameable_types,
    unreachable_pub,
    unsafe_code,
    clippy::allow_attributes,
    clippy::allow_attributes_without_reason,
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    clippy::dbg_macro,
    clippy::iter_over_hash_type,
    clippy::missing_errors_doc,
    clippy::missing_panics_doc,
    clippy::must_use_candidate,
    clippy::print_stderr,
    clippy::print_stdout,
    clippy::return_self_not_must_use,
    clippy::todo
)]

mod color;
mod error;
mod extraction;
mod extractor;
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

pub use color::{
    Ansi16,
    Ansi256,
    Cmyk,
    Color,
    Hsl,
    Hsv,
    Hue,
    Hwb,
    Lab,
    Lch,
    Okhsv,
    Oklab,
    Oklch,
    Rgb,
    Xyz,
};
pub use error::{Error, ErrorKind};
pub use extractor::Extractor;
pub use image::{ImageRef, PixelFormat, Position};
pub use mood::Mood;
pub use palette::Palette;
pub use query::{Effort, SwatchQuery};
pub use segmentation::Segmentation;
pub use swatch::Swatch;
