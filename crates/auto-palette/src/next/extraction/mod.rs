//! Extraction of the prominent colors of an image, in stages.
//!
//! 1. [`Preprocessor`](preprocessing::Preprocessor) scales the image down into the prepared image.
//! 2. Segmentation splits the prepared image into [`Segment`](segmentation::Segment)s of similar
//!    pixels, and [`Saliency`](saliency::Saliency) scores how much each one stands out.
//! 3. [`Grouping`](grouping::Grouping) puts segments of similar colors into a
//!    [`Group`](group::Group).
//! 4. [`Extractor`] places each group in the original image as a
//!    [`Candidate`](crate::next::candidate::Candidate).
//!
//! Every stage before the last works in the prepared image. A candidate has its position and weight
//! in the pixels of the original image.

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
mod segmentation;
#[cfg(test)]
mod test_helpers;

pub use extractor::Extractor;

use crate::next::candidate::Candidate;

/// The result of extracting colors from an image with an [`Extractor`].
#[derive(Debug, Clone)]
pub struct Extraction {
    /// The colors that may go into a palette, in a fixed order.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "read by Extraction::palette, which is not implemented yet"
        )
    )]
    candidates: Vec<Candidate>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extraction_is_send_sync() {
        // Assert: users can share the extraction across threads.
        fn assert_bounds<T: Send + Sync>() {}
        assert_bounds::<Extraction>();
    }
}
