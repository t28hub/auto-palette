//! Extraction of the prominent colors of an image, in stages.
//!
//! 1. [`Preprocessor`](preprocessing::Preprocessor) scales the image down into the prepared image.
//! 2. Segmentation splits the prepared image into [`Segment`](segment::Segment)s of similar
//!    pixels, and [`Saliency`](saliency::Saliency) scores how much each one stands out.
//! 3. [`Grouping`](grouping::Grouping) puts segments of similar colors into a
//!    [`Group`](group::Group).
//! 4. [`Extractor`] places each group in the original image as a
//!    [`Candidate`](crate::next::candidate::Candidate).
//!
//! Every stage before the last works in the prepared image, but weighs each prepared pixel by the
//! original pixels it stands for. The last stage places each candidate at an original pixel.

mod cell;
mod centroid;
mod clustering;
mod estimation;
mod extractor;
mod group;
mod grouping;
mod nearest;
mod point;
mod position;
mod preprocessing;
mod saliency;
mod segment;
mod segmentation;
#[cfg(test)]
mod test_helpers;

pub(crate) use extractor::Extractor;
