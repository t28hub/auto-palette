use super::{kmeans::KMeans, slic::Slic, snic::Snic};
use crate::next::{
    color::{AlphaColor, Color},
    image::ImageBuf,
};

/// The number of a segment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SegmentId(u32);

impl SegmentId {
    /// Creates a segment number.
    ///
    /// # Arguments
    /// * `index` - The number.
    ///
    /// # Returns
    /// The segment number.
    #[inline]
    pub(crate) const fn new(index: u32) -> Self {
        Self(index)
    }

    /// Returns the number as an index.
    ///
    /// # Returns
    /// The number, counted from 0.
    #[inline]
    pub(crate) const fn index(self) -> usize {
        self.0 as usize
    }
}

/// The segmentation algorithm to use.
#[derive(Debug, Clone)]
pub(crate) enum SegmentationAlgorithm {
    /// SNIC ([`Snic`]).
    Snic(Snic),
    /// K-means ([`KMeans`]).
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "selected by the builder, which is not implemented yet"
        )
    )]
    KMeans(KMeans),
    /// SLIC ([`Slic`]).
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "selected by the builder, which is not implemented yet"
        )
    )]
    Slic(Slic),
}

impl Default for SegmentationAlgorithm {
    fn default() -> Self {
        Self::Snic(Snic::default())
    }
}

impl SegmentationAlgorithm {
    /// Assigns each pixel of `image` to a segment.
    ///
    /// # Arguments
    /// * `image` - The image to split, with at least one opaque pixel.
    ///
    /// # Returns
    /// The segment of each pixel, row by row, or `None` for a pixel in no segment, such as a
    /// transparent pixel or noise. The numbers need not be contiguous, but stay below the number
    /// of pixels.
    pub(crate) fn label(&self, image: &ImageBuf<AlphaColor<Color>>) -> Vec<Option<SegmentId>> {
        match self {
            Self::Snic(snic) => snic.label(image),
            Self::KMeans(kmeans) => kmeans.label(image),
            Self::Slic(slic) => slic.label(image),
        }
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;
    use crate::next::testing::{color::BLACK, extraction::image};

    /// A 2x1 image of an opaque pixel and a transparent pixel.
    fn image_with_transparent_pixel() -> ImageBuf<AlphaColor<Color>> {
        image(&[[Some(BLACK), None]])
    }

    #[test]
    fn test_index() {
        // Act
        let actual = SegmentId::new(3).index();

        // Assert
        assert_eq!(actual, 3);
    }

    #[rstest]
    #[case::snic(
        SegmentationAlgorithm::Snic(Snic::default()),
        Snic::default().label(&image_with_transparent_pixel())
    )]
    #[case::kmeans(
        SegmentationAlgorithm::KMeans(KMeans::default()),
        KMeans::default().label(&image_with_transparent_pixel())
    )]
    #[case::slic(
        SegmentationAlgorithm::Slic(Slic::default()),
        Slic::default().label(&image_with_transparent_pixel())
    )]
    fn test_label(
        #[case] segmentation: SegmentationAlgorithm,
        #[case] expected: Vec<Option<SegmentId>>,
    ) {
        // Act
        let actual = segmentation.label(&image_with_transparent_pixel());

        // Assert
        assert_eq!(actual, expected);
    }
}
