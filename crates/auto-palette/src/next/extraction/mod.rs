//! Extraction of the prominent colors of an image, in stages.
//!
//! 1. [`Preprocessor`] scales the image down along a [`Scaling`] into the prepared image, and
//!    converts its colors.
//! 2. Segmentation splits the prepared image into [`Segment`](segment::Segment)s of similar
//!    pixels, and [`Saliency`](saliency::Saliency) scores how much each one stands out.
//! 3. [`Grouping`](grouping::Grouping) puts segments of similar colors into a [`Group`].
//!
//! [`Extractor`] runs the second and third stages. They work in the prepared image, but weigh each
//! prepared pixel by the original pixels it stands for and place each segment in the original
//! image, from the same [`Scaling`].
//!
//! [`Scaling`]: crate::next::image::Scaling

mod centroid;
mod clustering;
mod estimation;
mod extractor;
mod group;
mod grouping;
mod normalized_position;
mod point;
mod preprocessing;
mod saliency;
mod segment;
mod segmentation;

pub(crate) use self::{extractor::Extractor, group::Group, preprocessing::Preprocessor};
#[cfg(test)]
pub(crate) use self::{normalized_position::NormalizedPosition, point::Point};
