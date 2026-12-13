use crate::next::{
    ImageRef,
    color::{AlphaColor, LinearRgb},
    image::{ImageBuf, Position, Scaling},
};

/// Takes the original pixel at the center of the cell of each scaled pixel, also known as
/// [nearest-neighbor interpolation](https://en.wikipedia.org/wiki/Nearest-neighbor_interpolation).
///
/// It decodes only the pixels it keeps, so it is faster than area averaging on large images, but
/// it can miss small details.
///
/// # Arguments
/// * `image` - The image to scale, with at least one pixel.
/// * `scaling` - How to scale `image`, with at least one scaled pixel.
///
/// # Returns
/// The scaled image in linear RGB, one pixel for each cell.
pub(super) fn resample(image: &ImageRef<'_>, scaling: Scaling) -> ImageBuf<AlphaColor<LinearRgb>> {
    let size = scaling.scaled_size();
    let mut pixels = Vec::with_capacity(size.pixel_count());
    for y in 0..size.height {
        for x in 0..size.width {
            let original = scaling.center_of(Position::new(x, y));
            pixels.push(AlphaColor::from(image.pixel(original)));
        }
    }
    ImageBuf::new(size, pixels)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::next::{PixelFormat, color::Rgb, image::Size};

    /// An opaque gray pixel with the given 8-bit level.
    fn gray_pixel(level: u8) -> AlphaColor<LinearRgb> {
        AlphaColor::opaque(LinearRgb::from(Rgb::new(level, level, level)))
    }

    #[test]
    fn test_resample_same_size() {
        // Arrange
        let pixels = [10, 20, 30];
        let image = ImageRef::new(&pixels, 3, 1, PixelFormat::Luma8).unwrap();
        let scaling = Scaling::new(image.size(), Size::new(3, 1));

        // Act
        let actual = resample(&image, scaling);

        // Assert
        assert_eq!(actual.size(), Size::new(3, 1));
        assert_eq!(actual.pixels(), [10, 20, 30].map(gray_pixel));
    }

    #[test]
    fn test_resample_picks_centers() {
        // Arrange: 4x4 into 2x2 keeps the pixels at (1, 1), (3, 1), (1, 3), and (3, 3).
        let pixels = [
            0, 0, 0, 0, //
            0, 11, 0, 31, //
            0, 0, 0, 0, //
            0, 13, 0, 33, //
        ];
        let image = ImageRef::new(&pixels, 4, 4, PixelFormat::Luma8).unwrap();
        let scaling = Scaling::new(image.size(), Size::new(2, 2));

        // Act
        let actual = resample(&image, scaling);

        // Assert
        assert_eq!(actual.pixels(), [11, 31, 13, 33].map(gray_pixel));
    }

    #[test]
    fn test_resample_takes_pixel_in_its_cell() {
        // Arrange: 5 into 4 puts the original pixels (0, 1), 2, 3, and 4 in each scaled pixel.
        let pixels = [10, 20, 30, 40, 50];
        let image = ImageRef::new(&pixels, 5, 1, PixelFormat::Luma8).unwrap();
        let scaling = Scaling::new(image.size(), Size::new(4, 1));

        // Act
        let actual = resample(&image, scaling);

        // Assert
        assert_eq!(actual.pixels(), [20, 30, 40, 50].map(gray_pixel));
    }

    #[test]
    fn test_resample_keeps_alpha() {
        // Arrange: no averaging, so a transparent pixel keeps its own color.
        let pixels = [255, 255, 255, 0];
        let image = ImageRef::from_rgba8(&pixels, 1, 1).unwrap();
        let scaling = Scaling::new(image.size(), Size::new(1, 1));

        // Act
        let actual = resample(&image, scaling);

        // Assert
        assert_eq!(
            actual.pixels(),
            [AlphaColor::transparent(LinearRgb::new(1.0, 1.0, 1.0))]
        );
    }
}
