use super::resampling::{Resampler, ResamplingAlgorithm};
use crate::next::{
    ImageRef,
    color::{AlphaColor, Color},
    image::{ImageBuf, Scaling},
};

/// Prepares an image for extraction by scaling it down and converting its colors.
#[derive(Debug, Clone, Default)]
pub(crate) struct Preprocessor {
    /// The algorithm that computes the color of each scaled pixel.
    resampling: ResamplingAlgorithm,
}

impl Preprocessor {
    /// Prepares an [`ImageRef`] for extraction.
    ///
    /// 1. Scales the image down along the cells of `scaling` with `resampling`.
    /// 2. Converts each pixel to a [`Color`] and keeps its alpha. Fully transparent pixels become
    ///    black.
    ///
    /// # Arguments
    /// * `image` - The image to prepare.
    /// * `scaling` - How to scale `image` down, made for the size of `image`.
    ///
    /// # Returns
    /// The prepared image of colors, or an empty image if `image` has no pixels.
    ///
    /// # Panics
    /// Panics in debug builds if `scaling` is for an image of another size.
    pub(crate) fn preprocess(
        &self,
        image: &ImageRef<'_>,
        scaling: Scaling,
    ) -> ImageBuf<AlphaColor<Color>> {
        debug_assert_eq!(
            image.size(),
            scaling.original_size(),
            "the scaling is for an image of another size"
        );

        let size = scaling.scaled_size();
        if size.is_empty() {
            return ImageBuf::new(size, Vec::new());
        }

        let scaled = self.resampling.resample(image, scaling);
        scaled.map(|pixel| {
            if pixel.is_transparent() {
                AlphaColor::transparent(Color::BLACK)
            } else {
                pixel.map_color(Color::from_linear_rgb)
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;
    use crate::next::{PixelFormat, image::Size};

    #[test]
    fn test_preprocess_keeps_alpha() {
        // Arrange
        let pixels = [
            255, 255, 255, 255, // White
            255, 0, 0, 128, // Half-transparent red
            0, 0, 0, 0, // Transparent
        ];
        let image = ImageRef::from_rgba8(&pixels, 3, 1).unwrap();
        let scaling = Scaling::new(image.size(), image.size());

        // Act
        let actual = Preprocessor::default().preprocess(&image, scaling);

        // Assert
        let alphas: Vec<f64> = actual.pixels().iter().map(|pixel| pixel.alpha()).collect();
        assert_eq!(alphas, [1.0, 128.0 / 255.0, 0.0]);
    }

    #[test]
    fn test_preprocess_scales_down_to_scaled_size() {
        // Arrange
        let pixels = vec![0; 60 * 40];
        let image = ImageRef::new(&pixels, 60, 40, PixelFormat::Luma8).unwrap();
        let scaling = Scaling::new(image.size(), Size::new(3, 2));

        // Act
        let actual = Preprocessor::default().preprocess(&image, scaling);

        // Assert
        assert_eq!(actual.size(), Size::new(3, 2));
    }

    #[rstest]
    #[case::area(ResamplingAlgorithm::Area)]
    #[case::nearest(ResamplingAlgorithm::Nearest)]
    fn test_preprocess_transparent_is_black(#[case] resampling: ResamplingAlgorithm) {
        // Arrange: transparent white, which `Nearest` passes through with its color.
        let pixels = [255, 255, 255, 0];
        let image = ImageRef::from_rgba8(&pixels, 1, 1).unwrap();
        let scaling = Scaling::new(image.size(), image.size());
        let preprocessor = Preprocessor { resampling };

        // Act
        let actual = preprocessor.preprocess(&image, scaling);

        // Assert
        let [pixel] = actual.pixels() else {
            panic!("expected one pixel");
        };
        let color = pixel.color().to_oklab();
        assert_eq!((color.l, color.a, color.b), (0.0, 0.0, 0.0));
        assert!(pixel.is_transparent());
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "the scaling is for an image of another size")]
    fn test_preprocess_rejects_scaling_of_other_size() {
        // Arrange
        let pixels = [0; 4];
        let image = ImageRef::new(&pixels, 2, 2, PixelFormat::Luma8).unwrap();
        let scaling = Scaling::new(Size::new(4, 4), Size::new(2, 2));

        // Act
        let _ = Preprocessor::default().preprocess(&image, scaling);
    }

    #[rstest]
    #[case::empty(0, 0)]
    #[case::zero_width(0, 3)]
    #[case::zero_height(2, 0)]
    fn test_preprocess_empty(#[case] width: u32, #[case] height: u32) {
        // Arrange
        let image = ImageRef::from_rgba8(&[], width, height).unwrap();
        let scaling = Scaling::new(image.size(), image.size());

        // Act
        let actual = Preprocessor::default().preprocess(&image, scaling);

        // Assert
        assert_eq!(actual.size(), Size::new(width, height));
        assert!(actual.pixels().is_empty());
    }
}
