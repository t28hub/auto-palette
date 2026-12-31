mod algorithm;
#[cfg(test)]
mod assert;
pub mod color;
mod error;
mod image;
mod math;
#[cfg(feature = "unstable-next")]
pub mod next;
mod palette;
mod segmentation;
mod swatch;
mod theme;

pub use algorithm::Algorithm;
#[cfg(test)]
pub(crate) use assert::{assert_approx_eq, assert_color_eq};
pub use error::{
    Error,
    ExtractionError,
    ExtractionErrorKind,
    ImageError,
    SelectionError,
    SelectionErrorKind,
    UnsupportedError,
    UnsupportedErrorKind,
};
pub use image::{ImageData, Rgba, filter::Filter};
pub use math::FloatNumber;
pub use palette::Palette;
pub use swatch::Swatch;
pub use theme::Theme;

#[doc = include_str!("../README.md")]
#[cfg(all(doctest, feature = "image"))]
pub struct ReadmeDoctests;
