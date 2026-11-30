mod centroid;
mod clustering;
mod estimation;
mod extractor;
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
