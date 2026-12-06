use super::{area::AreaAverage, nearest::NearestNeighbor};
use crate::next::{
    ImageRef,
    color::{AlphaColor, LinearRgb},
    image::{ImageBuf, Scaling},
};

/// An algorithm that scales an image to a given size.
///
/// Implementations read pixels with [`ImageRef::pixel_rows`] or [`ImageRef::pixel`] and convert
/// them into [`AlphaColor<LinearRgb>`], so they only work on linear values.
pub(crate) trait Resampler {
    /// Scales `image` down along the cells of `scaling`.
    ///
    /// # Arguments
    /// * `image` - The image to scale, with at least one pixel.
    /// * `scaling` - How to scale `image`, with at least one scaled pixel.
    ///
    /// # Returns
    /// The scaled image in linear RGB, one pixel for each cell.
    fn resample(&self, image: &ImageRef<'_>, scaling: Scaling) -> ImageBuf<AlphaColor<LinearRgb>>;
}

/// The resampling algorithm to use.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) enum ResamplingAlgorithm {
    /// Area averaging ([`AreaAverage`]).
    #[default]
    Area,
    /// Nearest neighbor ([`NearestNeighbor`]).
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "selected by the builder, which is not implemented yet"
        )
    )]
    Nearest,
}

impl Resampler for ResamplingAlgorithm {
    fn resample(&self, image: &ImageRef<'_>, scaling: Scaling) -> ImageBuf<AlphaColor<LinearRgb>> {
        match self {
            Self::Area => AreaAverage.resample(image, scaling),
            Self::Nearest => NearestNeighbor.resample(image, scaling),
        }
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;
    use crate::next::{PixelFormat, image::Size};

    #[rstest]
    #[case::area(ResamplingAlgorithm::Area)]
    #[case::nearest(ResamplingAlgorithm::Nearest)]
    fn test_resample(#[case] resampling: ResamplingAlgorithm) {
        // Arrange
        let pixels = [255; 4 * 4];
        let image = ImageRef::new(&pixels, 4, 4, PixelFormat::Luma8).unwrap();

        // Act
        let scaling = Scaling::new(image.size(), Size::new(2, 2));
        let actual = resampling.resample(&image, scaling);

        // Assert
        let white = AlphaColor::opaque(LinearRgb::new(1.0, 1.0, 1.0));
        assert_eq!(actual.size(), Size::new(2, 2));
        assert_eq!(actual.pixels(), [white; 4]);
    }
}
