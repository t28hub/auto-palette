#![cfg(feature = "unstable-next")]

use std::num::NonZeroU32;

use approx::assert_abs_diff_eq;
use auto_palette::next::{
    Effort,
    Extractor,
    ImageRef,
    Palette,
    Position,
    Segmentation,
    Swatch,
    SwatchQuery,
};
use proptest::{collection::vec, prelude::*, sample::select};

/// An image in RGBA.
#[derive(Debug, Clone)]
struct RgbaPixels {
    /// The bytes of the pixels, row by row.
    pixels: Vec<u8>,
    /// The width in pixels.
    width: u32,
    /// The height in pixels.
    height: u32,
}

impl RgbaPixels {
    /// Extracts the palette of the image.
    fn extract(&self, extractor: &Extractor) -> Palette {
        let image = ImageRef::from_rgba8(&self.pixels, self.width, self.height).unwrap();
        extractor.extract(image).unwrap()
    }

    /// Checks whether a position is inside the image.
    fn contains(&self, position: Position) -> bool {
        position.x < self.width && position.y < self.height
    }

    /// Checks whether every pixel is fully transparent.
    fn is_transparent(&self) -> bool {
        let (pixels, _) = self.pixels.as_chunks::<4>();
        pixels.iter().all(|[_, _, _, alpha]| *alpha == 0)
    }
}

/// Generates images of one to five colors, so that many pixels are equal.
fn any_image() -> impl Strategy<Value = RgbaPixels> {
    let alpha = prop_oneof![Just(0), Just(255), any::<u8>()];
    let color = (any::<[u8; 3]>(), alpha).prop_map(|([r, g, b], a)| [r, g, b, a]);
    (1..=32u32, 1..=32u32, vec(color, 1..=5)).prop_flat_map(|(width, height, colors)| {
        let pixel_count = (width * height) as usize;
        vec(select(colors), pixel_count).prop_map(move |pixels| RgbaPixels {
            pixels: pixels.concat(),
            width,
            height,
        })
    })
}

/// Generates extractors of every segmentation, some of which scale the images down.
fn any_extractor() -> impl Strategy<Value = Extractor> {
    let segmentation = select(vec![
        Segmentation::Dbscan,
        Segmentation::KMeans,
        Segmentation::Slic,
        Segmentation::Snic,
        Segmentation::Wu,
    ]);
    (segmentation, 1..=1024u32).prop_map(|(segmentation, max_pixels)| {
        Palette::extractor()
            .segmentation(segmentation)
            .max_pixels(NonZeroU32::new(max_pixels).unwrap())
    })
}

/// Generates every effort.
fn any_effort() -> impl Strategy<Value = Effort> {
    select(vec![Effort::High, Effort::Medium, Effort::Low])
}

/// Computes what the ratios of the swatches of an image add up to.
fn expected_total(image: &RgbaPixels) -> f64 {
    if image.is_transparent() { 0.0 } else { 1.0 }
}

proptest! {
    #[test]
    fn test_extract_positions_inside_image(image in any_image(), extractor in any_extractor()) {
        // Act
        let actual = image.extract(&extractor);

        // Assert
        for swatch in actual.swatches() {
            let position = swatch.position();
            prop_assert!(image.contains(position), "{position:?} is outside the image");
        }
    }

    #[test]
    fn test_extract_ratios_sum_to_one(image in any_image(), extractor in any_extractor()) {
        // Act
        let actual = image.extract(&extractor);

        // Assert
        let total: f64 = actual.swatches().iter().map(Swatch::ratio).sum();
        assert_abs_diff_eq!(total, expected_total(&image), epsilon = 1e-9);
    }

    #[test]
    fn test_extract_same_swatches_from_same_image(
        image in any_image(),
        extractor in any_extractor(),
    ) {
        // Act
        let first = image.extract(&extractor);
        let second = image.extract(&extractor);

        // Assert
        prop_assert_eq!(first.swatches(), second.swatches());
    }

    #[test]
    fn test_select_swatches_respects_count(
        image in any_image(),
        extractor in any_extractor(),
        count in 0..=8usize,
        effort in any_effort(),
    ) {
        // Arrange
        let palette = image.extract(&extractor);
        let query = SwatchQuery::new(count).effort(effort);

        // Act
        let actual = palette.select_swatches(query);

        // Assert
        let limit = count.min(palette.len());
        prop_assert!(actual.len() <= limit, "selected {} swatches, limit {}", actual.len(), limit);
    }

    #[test]
    fn test_select_swatches_positions_inside_image(
        image in any_image(),
        extractor in any_extractor(),
        count in 1..=8usize,
        effort in any_effort(),
    ) {
        // Arrange
        let palette = image.extract(&extractor);
        let query = SwatchQuery::new(count).effort(effort);

        // Act
        let actual = palette.select_swatches(query);

        // Assert
        for swatch in actual {
            let position = swatch.position();
            prop_assert!(image.contains(position), "{position:?} is outside the image");
        }
    }

    #[test]
    fn test_select_swatches_ratios_sum_to_one(
        image in any_image(),
        extractor in any_extractor(),
        count in 1..=8usize,
        effort in any_effort(),
    ) {
        // Arrange
        let palette = image.extract(&extractor);
        let query = SwatchQuery::new(count).effort(effort);

        // Act
        let actual = palette.select_swatches(query);

        // Assert
        let total: f64 = actual.iter().map(Swatch::ratio).sum();
        assert_abs_diff_eq!(total, expected_total(&image), epsilon = 1e-9);
    }

    #[test]
    fn test_select_swatches_same_from_same_image(
        image in any_image(),
        extractor in any_extractor(),
        count in 1..=8usize,
        effort in any_effort(),
    ) {
        // Arrange
        let first_palette = image.extract(&extractor);
        let second_palette = image.extract(&extractor);
        let query = SwatchQuery::new(count).effort(effort);

        // Act
        let first = first_palette.select_swatches(query.clone());
        let second = second_palette.select_swatches(query);

        // Assert
        prop_assert_eq!(first, second);
    }
}
