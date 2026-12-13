use std::ops::Range;

use super::Resampler;
use crate::next::{
    ImageRef,
    color::{AlphaColor, LinearRgb},
    image::{ImageBuf, Position, Scaling},
};

/// Averages the pixels that fall in each scaled pixel, also known as
/// [box sampling](https://en.wikipedia.org/wiki/Image_scaling#Box_sampling).
pub(super) struct AreaAverage;

impl Resampler for AreaAverage {
    fn resample(&self, image: &ImageRef<'_>, scaling: Scaling) -> ImageBuf<AlphaColor<LinearRgb>> {
        let size = scaling.scaled_size();
        let width = size.width as usize;
        // The scaled column of each original column, and likewise for rows.
        let scaled_xs = map_to_scaled(size.width, |scaled_x| scaling.columns_of(scaled_x));
        let scaled_ys = map_to_scaled(size.height, |scaled_y| scaling.rows_of(scaled_y));
        let mut sums = vec![[0.0; 4]; size.pixel_count()];
        for (row, &scaled_y) in image.pixel_rows().zip(&scaled_ys) {
            let sums = &mut sums[scaled_y * width..][..width];
            for (pixel, &scaled_x) in row.zip(&scaled_xs) {
                let pixel = AlphaColor::<LinearRgb>::from(pixel);
                let LinearRgb { r, g, b } = pixel.color();
                let alpha = pixel.alpha();
                // Weight the color by alpha so that transparent pixels add no color.
                let sum = &mut sums[scaled_x];
                sum[0] += r * alpha;
                sum[1] += g * alpha;
                sum[2] += b * alpha;
                sum[3] += alpha;
            }
        }

        let mut pixels = Vec::with_capacity(sums.len());
        for (scaled_y, row_sums) in (0..size.height).zip(sums.chunks_exact(width)) {
            for (scaled_x, &sum) in (0..size.width).zip(row_sums) {
                let count = scaling.pixel_count_of(Position::new(scaled_x, scaled_y));
                pixels.push(average(sum, count));
            }
        }
        ImageBuf::new(size, pixels)
    }
}

/// Maps each original index to the scaled index whose cell holds it.
///
/// # Arguments
/// * `scaled` - The number of scaled pixels along one side, at least one.
/// * `cell_of` - Returns the original indices in the cell of a scaled index.
///
/// # Returns
/// The scaled index of each original index.
fn map_to_scaled(scaled: u32, cell_of: impl Fn(u32) -> Range<u32>) -> Vec<usize> {
    // The last cell ends at the number of original pixels.
    let original = cell_of(scaled - 1).end;
    let mut scaled_indices = Vec::with_capacity(original as usize);
    for index in 0..scaled {
        let cell = cell_of(index);
        scaled_indices.extend(cell.map(|_| index as usize));
    }
    scaled_indices
}

/// Averages the alpha-weighted sums of the pixels in one scaled pixel.
///
/// # Arguments
/// * `sum` - The sums of `r * alpha`, `g * alpha`, `b * alpha`, and `alpha`.
/// * `count` - The number of original pixels in the scaled pixel.
///
/// # Returns
/// The average color and alpha. If every pixel is transparent, the color is finite but unspecified.
fn average([r, g, b, alpha]: [f64; 4], count: u64) -> AlphaColor<LinearRgb> {
    let color = if alpha > 0.0 {
        LinearRgb::new(r / alpha, g / alpha, b / alpha)
    } else {
        LinearRgb::new(0.0, 0.0, 0.0)
    };
    let count = count as f64;
    AlphaColor::new(color, alpha / count).expect("an average of alpha values is an alpha value")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::next::{PixelFormat, image::Size};

    const LINEAR_RED: LinearRgb = LinearRgb::new(1.0, 0.0, 0.0);
    const LINEAR_BLUE: LinearRgb = LinearRgb::new(0.0, 0.0, 1.0);
    const LINEAR_WHITE: LinearRgb = LinearRgb::new(1.0, 1.0, 1.0);
    const LINEAR_GRAY: LinearRgb = LinearRgb::new(0.5, 0.5, 0.5);
    const LINEAR_BLACK: LinearRgb = LinearRgb::new(0.0, 0.0, 0.0);

    #[test]
    fn test_resample_same_size() {
        // Arrange
        let pixels = [
            255, 0, 0, 255, // Red
            0, 0, 255, 255, // Blue
        ];
        let image = ImageRef::from_rgba8(&pixels, 2, 1).unwrap();
        let scaling = Scaling::new(image.size(), Size::new(2, 1));

        // Act
        let actual = AreaAverage.resample(&image, scaling);

        // Assert
        assert_eq!(actual.size(), Size::new(2, 1));
        assert_eq!(
            actual.pixels(),
            [
                AlphaColor::opaque(LINEAR_RED),
                AlphaColor::opaque(LINEAR_BLUE)
            ]
        );
    }

    #[test]
    fn test_resample_averages_in_linear_light() {
        // Arrange: black and white, which average to 0.5 in linear light, not in sRGB.
        let pixels = [0, 255, 255, 0];
        let image = ImageRef::new(&pixels, 2, 2, PixelFormat::Luma8).unwrap();
        let scaling = Scaling::new(image.size(), Size::new(1, 1));

        // Act
        let actual = AreaAverage.resample(&image, scaling);

        // Assert
        assert_eq!(actual.pixels(), [AlphaColor::opaque(LINEAR_GRAY)]);
    }

    #[test]
    fn test_resample_weights_by_alpha() {
        // Arrange: a transparent pixel adds no color.
        let pixels = [
            255, 0, 0, 255, // Red
            0, 255, 0, 0, // Transparent green
        ];
        let image = ImageRef::from_rgba8(&pixels, 2, 1).unwrap();
        let scaling = Scaling::new(image.size(), Size::new(1, 1));

        // Act
        let actual = AreaAverage.resample(&image, scaling);

        // Assert
        assert_eq!(actual.pixels(), [AlphaColor::new(LINEAR_RED, 0.5).unwrap()]);
    }

    #[test]
    fn test_resample_transparent() {
        // Arrange
        let pixels = [255, 255, 255, 0];
        let image = ImageRef::from_rgba8(&pixels, 1, 1).unwrap();
        let scaling = Scaling::new(image.size(), Size::new(1, 1));

        // Act
        let actual = AreaAverage.resample(&image, scaling);

        // Assert: the color is left to the caller, but it must not be NaN.
        let [pixel] = actual.pixels() else {
            panic!("expected one pixel");
        };
        let LinearRgb { r, g, b } = pixel.color();
        assert!(pixel.is_transparent());
        assert!(r.is_finite() && g.is_finite() && b.is_finite());
    }

    #[test]
    fn test_resample_uneven_ratio() {
        // Arrange: 3 columns into 2, so the scaled pixels average 2 and 1 original pixels.
        let pixels = [255, 255, 0];
        let image = ImageRef::new(&pixels, 3, 1, PixelFormat::Luma8).unwrap();
        let scaling = Scaling::new(image.size(), Size::new(2, 1));

        // Act
        let actual = AreaAverage.resample(&image, scaling);

        // Assert
        assert_eq!(
            actual.pixels(),
            [
                AlphaColor::opaque(LINEAR_WHITE),
                AlphaColor::opaque(LINEAR_BLACK)
            ]
        );
    }
}
