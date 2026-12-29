//! Work-in-progress API for auto-palette 1.0.0.
//!
//! Unstable: not covered by semver, and may change or be removed in any release.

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
