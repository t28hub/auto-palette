//! Extraction of the prominent colors of an image, in stages.
//!
//! 1. [`Preprocessor`] scales the image down along a [`Scaling`] into the prepared image, and
//!    converts its colors.
//! 2. [`SegmentationAlgorithm`] splits the prepared image into [`Segment`](segment::Segment)s of
//!    similar pixels, and [`Saliency`] scores how much each one stands out.
//! 3. [`Grouping`] joins segments into [`SegmentGroup`](group::SegmentGroup)s.
//! 4. [`Placement`] finds the position of each group.
//!
//! Each group becomes an [`ExtractedColor`]. The stages after the first work in the prepared image,
//! but measure the area of each segment in original pixels and place each group in the original
//! image, from the same [`Scaling`].
//!
//! [`Scaling`]: crate::next::image::Scaling

mod centroid;
mod clustering;
mod color;
mod estimation;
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
    color::ExtractedColor,
    estimation::Estimation,
    grouping::Grouping,
    placement::Placement,
    preprocessing::Preprocessor,
    saliency::Saliency,
    segment::summarize_segments,
    segmentation::SegmentationAlgorithm,
};
#[cfg(test)]
pub(crate) use self::{point::Point, segment::Segment};
