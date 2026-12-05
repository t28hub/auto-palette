#![cfg(all(feature = "unstable-next", feature = "image-0_25"))]

use auto_palette::next::{Palette, Swatch};
use image::RgbaImage;
use rstest::rstest;

/// Loads an image of `gfx` as RGBA.
fn load(path: &str) -> RgbaImage {
    image::open(format!("../../gfx/{path}"))
        .expect("the image is in gfx")
        .to_rgba8()
}

/// Formats the colors of swatches as hexadecimal strings, sorted.
fn sorted_hex_strings(swatches: &[Swatch]) -> Vec<String> {
    let mut strings: Vec<String> = swatches
        .iter()
        .map(|swatch| swatch.color().to_hex_string())
        .collect();
    strings.sort();
    strings
}

#[rstest]
#[case::black("colors/black.png", "#000000")]
#[case::gray("colors/gray.png", "#808080")]
#[case::white("colors/white.png", "#ffffff")]
#[case::red("colors/red.png", "#ff0000")]
#[case::green("colors/green.png", "#00ff00")]
#[case::blue("colors/blue.png", "#0000ff")]
fn test_extract_single_color(#[case] path: &str, #[case] expected: &str) {
    // Arrange
    let image = load(path);

    // Act
    let actual = Palette::extract(&image).unwrap();

    // Assert
    assert_eq!(sorted_hex_strings(actual.swatches()), [expected]);
}

#[test]
fn test_extract_transparent_image() {
    // Arrange
    let image = load("colors/transparent.png");

    // Act
    let actual = Palette::extract(&image).unwrap();

    // Assert
    assert!(actual.is_empty());
}

#[test]
fn test_select_swatches_flag_colors() {
    // Arrange: the six colors of the flag of South Africa.
    let palette = Palette::extract(&load("flags/za.png")).unwrap();

    // Act
    let actual = palette.select_swatches(6);

    // Assert
    let expected = [
        "#000000", "#001489", "#007749", "#e03c31", "#ffb81c", "#ffffff",
    ];
    assert_eq!(sorted_hex_strings(&actual), expected);
}

#[rstest]
#[case::flag_of_nepal("flags/np.png")]
#[case::flag_of_the_uk("flags/uk.png")]
fn test_select_swatches_positions_show_their_colors_in_small_image(#[case] path: &str) {
    // Arrange: an image small enough not to be scaled down.
    let image = load(path);
    let palette = Palette::extract(&image).unwrap();

    // Act
    let actual = palette.select_swatches(6);

    // Assert: the pixel looks like the swatch, about one just noticeable difference at most.
    for swatch in actual {
        let (x, y) = swatch.position();
        let pixel = image.get_pixel(x, y);
        let rgb = swatch.color().to_rgb();
        let differences = [
            rgb.r.abs_diff(pixel[0]),
            rgb.g.abs_diff(pixel[1]),
            rgb.b.abs_diff(pixel[2]),
        ];
        assert!(
            differences.iter().all(|&difference| difference <= 16),
            "{} at ({x}, {y}) is {pixel:?}",
            swatch.color().to_hex_string()
        );
    }
}

#[test]
fn test_extract_places_color_on_its_pixel_when_scaled_by_fraction() {
    // Arrange: a transparent 257x256 image but for an opaque white column 2, scaled by a fraction.
    let mut image = RgbaImage::new(257, 256);
    for y in 0..256 {
        image.put_pixel(2, y, image::Rgba([255, 255, 255, 255]));
    }

    // Act
    let actual = Palette::extract(&image).unwrap();

    // Assert
    let (x, _) = actual.swatches()[0].position();
    assert_eq!(x, 2);
}

#[test]
fn test_select_swatches_ratios_sum_to_one() {
    // Arrange
    let palette = Palette::extract(&load("parrots_rgba8.png")).unwrap();

    // Act
    let actual = palette.select_swatches(6);

    // Assert
    let total: f64 = actual.iter().map(Swatch::ratio).sum();
    assert!((total - 1.0).abs() < 1e-9);
}
