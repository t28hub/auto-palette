//! Extraction of the prominent colors of an image, in stages.
//!
//! 1. [`Preprocessor`] scales the image down along a [`Scaling`] into the prepared image, and
//!    converts its colors.
//! 2. Segmentation splits the prepared image into [`Segment`](segment::Segment)s of similar
//!    pixels, and [`Saliency`](saliency::Saliency) scores how much each one stands out.
//! 3. [`Grouping`](grouping::Grouping) joins segments into [`SegmentGroup`](group::SegmentGroup)s.
//! 4. [`Placement`](placement::Placement) finds the position of each group.
//!
//! [`Extractor`] runs the stages after the first and returns [`ExtractedColor`]s. These stages work
//! in the prepared image, but weigh each prepared pixel by the original pixels it stands for and
//! place each group in the original image, from the same [`Scaling`].
//!
//! [`Scaling`]: crate::next::image::Scaling

mod centroid;
mod clustering;
mod estimation;
mod extractor;
mod group;
mod grouping;
mod placement;
mod point;
mod preprocessing;
mod saliency;
mod segment;
mod segmentation;
mod tolerance;

pub(crate) use self::{
    extractor::{ExtractedColor, Extractor},
    preprocessing::Preprocessor,
};
#[cfg(test)]
pub(crate) use self::{point::Point, segment::Segment};
