use super::{dbscan::Dbscan, kmeans::KMeans, slic::Slic, snic::Snic, wu::Wu};
use crate::next::{
    Segmentation,
    color::{AlphaColor, Color},
    image::ImageBuf,
};

/// The number of a segment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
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
    /// DBSCAN ([`Dbscan`]).
    Dbscan(Dbscan),
    /// K-means ([`KMeans`]).
    KMeans(KMeans),
    /// SLIC ([`Slic`]).
    Slic(Slic),
    /// SNIC ([`Snic`]).
    Snic(Snic),
    /// Wu's color quantization ([`Wu`]).
    Wu(Wu),
}

impl Default for SegmentationAlgorithm {
    fn default() -> Self {
        Self::from(Segmentation::default())
    }
}

impl From<Segmentation> for SegmentationAlgorithm {
    fn from(segmentation: Segmentation) -> Self {
        match segmentation {
            Segmentation::Dbscan => Self::Dbscan(Dbscan::default()),
            Segmentation::KMeans => Self::KMeans(KMeans::default()),
            Segmentation::Slic => Self::Slic(Slic::default()),
            Segmentation::Snic => Self::Snic(Snic::default()),
            Segmentation::Wu => Self::Wu(Wu::default()),
        }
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
            Self::Dbscan(dbscan) => dbscan.label(image),
            Self::KMeans(kmeans) => kmeans.label(image),
            Self::Slic(slic) => slic.label(image),
            Self::Snic(snic) => snic.label(image),
            Self::Wu(wu) => wu.label(image),
        }
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;
    use crate::next::{
        image::Size,
        testing::{
            color::{BLACK, gradient},
            extraction::image,
        },
    };

    /// A 2x1 image of an opaque pixel and a transparent pixel.
    fn image_with_transparent_pixel() -> ImageBuf<AlphaColor<Color>> {
        image(&[[Some(BLACK), None]])
    }

    /// A 16x16 gradient, which each algorithm splits in its own way.
    fn gradient_image() -> ImageBuf<AlphaColor<Color>> {
        let pixels = gradient::<256>().map(AlphaColor::opaque);
        ImageBuf::new(Size::new(16, 16), pixels.to_vec())
    }

    #[test]
    fn test_index() {
        // Act
        let actual = SegmentId::new(3).index();

        // Assert
        assert_eq!(actual, 3);
    }

    #[rstest]
    #[case::dbscan(Segmentation::Dbscan, Dbscan::default().label(&gradient_image()))]
    #[case::kmeans(Segmentation::KMeans, KMeans::default().label(&gradient_image()))]
    #[case::slic(Segmentation::Slic, Slic::default().label(&gradient_image()))]
    #[case::snic(Segmentation::Snic, Snic::default().label(&gradient_image()))]
    #[case::wu(Segmentation::Wu, Wu::default().label(&gradient_image()))]
    fn test_from_segmentation(
        #[case] segmentation: Segmentation,
        #[case] expected: Vec<Option<SegmentId>>,
    ) {
        // Act
        let actual = SegmentationAlgorithm::from(segmentation);

        // Assert
        assert_eq!(actual.label(&gradient_image()), expected);
    }

    #[rstest]
    #[case::dbscan(
        SegmentationAlgorithm::Dbscan(Dbscan::default()),
        Dbscan::default().label(&image_with_transparent_pixel())
    )]
    #[case::kmeans(
        SegmentationAlgorithm::KMeans(KMeans::default()),
        KMeans::default().label(&image_with_transparent_pixel())
    )]
    #[case::slic(
        SegmentationAlgorithm::Slic(Slic::default()),
        Slic::default().label(&image_with_transparent_pixel())
    )]
    #[case::snic(
        SegmentationAlgorithm::Snic(Snic::default()),
        Snic::default().label(&image_with_transparent_pixel())
    )]
    #[case::wu(
        SegmentationAlgorithm::Wu(Wu::default()),
        Wu::default().label(&image_with_transparent_pixel())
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
