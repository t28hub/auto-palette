#![cfg(all(feature = "unstable-next", feature = "image-0_25"))]

use std::path::Path;

use auto_palette::{
    assert_approx_eq,
    next::{Mood, Palette, Segmentation, Swatch, SwatchQuery},
};
use image::RgbaImage;
use rstest::rstest;

/// Loads an image of `gfx` as RGBA.
///
/// # Arguments
/// * `path` - The path of the image, relative to `gfx`.
///
/// # Returns
/// The pixels of the image as RGBA.
///
/// # Panics
/// Panics if the image cannot be opened.
fn load<P>(path: P) -> RgbaImage
where
    P: AsRef<Path>,
{
    let path = Path::new("../../gfx").join(path);
    image::open(path).expect("the image is in gfx").to_rgba8()
}

/// Formats the colors of swatches as sorted hex strings.
///
/// # Arguments
/// * `swatches` - The swatches to format.
///
/// # Returns
/// The colors as `#rrggbb` strings, in ascending order.
fn format_sorted_hex_strings(swatches: &[Swatch]) -> Vec<String> {
    let mut hex_strings: Vec<String> = swatches
        .iter()
        .map(|swatch| swatch.color().to_hex_string())
        .collect();
    hex_strings.sort();
    hex_strings
}

/// Finds the swatch of a color.
///
/// # Arguments
/// * `swatches` - The swatches to search.
/// * `color` - The color as a `#rrggbb` string.
///
/// # Returns
/// The first swatch of the color.
///
/// # Panics
/// Panics if no swatch has the color.
fn find_swatch<'a>(swatches: &'a [Swatch], color: &str) -> &'a Swatch {
    for swatch in swatches {
        if swatch.color().to_hex_string() == color {
            return swatch;
        }
    }
    panic!("no swatch has {color}");
}

#[rstest]
#[case::black("colors/black.png", "#000000")]
#[case::gray("colors/gray.png", "#808080")]
#[case::white("colors/white.png", "#ffffff")]
#[case::red("colors/red.png", "#ff0000")]
#[case::green("colors/green.png", "#00ff00")]
#[case::blue("colors/blue.png", "#0000ff")]
fn test_extract_single_color<P>(#[case] path: P, #[case] expected: &str)
where
    P: AsRef<Path>,
{
    // Arrange
    let image = load(path);

    // Act
    let actual = Palette::extract(&image).unwrap();

    // Assert
    let swatches = actual.swatches();
    assert_eq!(swatches.len(), 1);
    assert_eq!(swatches[0].color().to_hex_string(), expected);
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
fn test_extract_scattered_opaque_pixels() {
    // Arrange
    let image = load("checkerboard.png");

    // Act
    let actual = Palette::extract(&image).unwrap();

    // Assert
    // At most one swatch for each of the 128 segments, though no opaque pixel touches another.
    assert_eq!(actual.len(), 93);
}

#[rstest]
#[case::flag_of_dk("flags/dk.png", &["#c8102e", "#ffffff"])]
#[case::flag_of_np("flags/np.png", &["#003893", "#dc143c", "#ffffff"])]
#[case::flag_of_uk("flags/uk.png", &["#012169", "#c8102e", "#ffffff"])]
#[case::flag_of_my("flags/my.png", &["#000066", "#cc0000", "#ffcc00", "#ffffff"])]
#[case::flag_of_kn("flags/kn.png", &["#000000", "#009739", "#c8102e", "#ffcd00", "#ffffff"])]
#[case::flag_of_za("flags/za.png", &["#000000", "#001489", "#007749", "#e03c31", "#ffb81c", "#ffffff"])]
fn test_select_swatches_flag_colors<P>(#[case] path: P, #[case] expected: &[&str])
where
    P: AsRef<Path>,
{
    // Arrange
    let palette = Palette::extract(&load(path)).unwrap();

    // Act
    let actual = palette.select_swatches(expected.len());

    // Assert
    assert_eq!(format_sorted_hex_strings(&actual), expected);
}

#[rstest]
#[case::dbscan(Segmentation::Dbscan)]
#[case::kmeans(Segmentation::KMeans)]
#[case::slic(Segmentation::Slic)]
#[case::snic(Segmentation::Snic)]
fn test_extract_flag_colors_with_segmentation(#[case] segmentation: Segmentation) {
    // Arrange
    let image = load("flags/za.png");
    let builder = Palette::builder().segmentation(segmentation);

    // Act
    let actual = builder.extract(&image).unwrap();

    // Assert
    let swatches = actual.select_swatches(6);
    assert_eq!(
        format_sorted_hex_strings(&swatches),
        [
            "#000000", "#001489", "#007749", "#e03c31", "#ffb81c", "#ffffff"
        ]
    );
}

#[rstest]
#[case::flag_of_dk("flags/dk.png", &["#c8102e", "#ffffff"])]
#[case::flag_of_np("flags/np.png", &["#003893", "#dc143c", "#ffffff"])]
#[case::flag_of_uk("flags/uk.png", &["#012169", "#c8102e", "#ffffff"])]
#[case::flag_of_my("flags/my.png", &["#000066", "#cc0000", "#ffcc00", "#ffffff"])]
#[case::flag_of_kn("flags/kn.png", &["#000000", "#009739", "#c8102e", "#ffcd00", "#ffffff"])]
#[case::flag_of_za("flags/za.png", &["#000000", "#001489", "#007749", "#e03c31", "#ffb81c", "#ffffff"])]
fn test_select_swatches_flag_positions<P>(#[case] path: P, #[case] expected: &[&str])
where
    P: AsRef<Path>,
{
    // Arrange
    let image = load(path);
    let palette = Palette::extract(&image).unwrap();

    // Act
    let actual = palette.select_swatches(expected.len());

    // Assert
    for &color in expected {
        let swatch = find_swatch(&actual, color);
        let position = swatch.position();
        let [r, g, b, _] = image.get_pixel(position.x, position.y).0;
        let pixel = format!("#{r:02x}{g:02x}{b:02x}");
        assert_eq!(pixel, color);
    }
}

#[rstest]
#[case::dark(Mood::DARK, &["#2e2f27", "#4e625a", "#504f38", "#50672c", "#696249", "#6e2a22"])]
#[case::light(Mood::LIGHT, &["#ce9297", "#d2ceb1", "#d4c9d8", "#dfabb0", "#e8c6bc", "#f8f4dc"])]
#[case::muted(Mood::MUTED, &["#2e2f27", "#5c939a", "#679145", "#696249", "#8b3730", "#b4b591"])]
#[case::pastel(Mood::PASTEL, &["#d4c9d8", "#dac7cd", "#dfabb0", "#e8c6bc", "#f8f4dc"])]
#[case::vivid(Mood::VIVID, &["#d9af1b", "#e24641", "#e2b40d", "#e4bc1d", "#ecba0c", "#f9c506"])]
fn test_select_swatches_by_mood(#[case] mood: Mood, #[case] expected: &[&str]) {
    // Arrange
    let palette = Palette::extract(&load("parrots_rgba8.png")).unwrap();
    let query = SwatchQuery::new(6).mood(mood);

    // Act
    let actual = palette.select_swatches(query);

    // Assert
    assert_eq!(format_sorted_hex_strings(&actual), expected);
}

#[rstest]
#[case::black("colors/black.png", "#000000")]
#[case::gray("colors/gray.png", "#808080")]
#[case::white("colors/white.png", "#ffffff")]
fn test_select_swatches_of_gray_without_saturation<P>(#[case] path: P, #[case] expected: &str)
where
    P: AsRef<Path>,
{
    // Arrange
    let palette = Palette::extract(&load(path)).unwrap();
    let query = SwatchQuery::new(6).mood(Mood::saturation(..=0.0));

    // Act
    let actual = palette.select_swatches(query);

    // Assert
    assert_eq!(format_sorted_hex_strings(&actual), [expected]);
}

#[test]
fn test_extract_position_scaled_by_fraction() {
    // Arrange: a transparent 257x256 image but for an opaque white column 2, scaled by a fraction.
    let mut image = RgbaImage::new(257, 256);
    for y in 0..256 {
        image.put_pixel(2, y, image::Rgba([255, 255, 255, 255]));
    }

    // Act
    let actual = Palette::extract(&image).unwrap();

    // Assert
    assert_eq!(actual.swatches()[0].position().x, 2);
}

#[test]
fn test_extract_ratio_scaled_by_fraction() {
    // Arrange: a transparent 257x256 image but for opaque black columns 0 and 1 and an opaque white
    // column 256, scaled by a fraction so that only the black columns share a scaled column.
    let mut image = RgbaImage::new(257, 256);
    for y in 0..256 {
        image.put_pixel(0, y, image::Rgba([0, 0, 0, 255]));
        image.put_pixel(1, y, image::Rgba([0, 0, 0, 255]));
        image.put_pixel(256, y, image::Rgba([255, 255, 255, 255]));
    }

    // Act
    let actual = Palette::extract(&image).unwrap();

    // Assert
    let swatches = actual.swatches();
    assert_eq!(swatches.len(), 2);
    assert_eq!(swatches[0].color().to_hex_string(), "#000000");
    assert_approx_eq!(swatches[0].ratio(), 2.0 / 3.0, 1e-9);
    assert_approx_eq!(swatches[1].ratio(), 1.0 / 3.0, 1e-9);
}

#[test]
fn test_select_swatches_ratios_sum_to_one() {
    // Arrange
    let palette = Palette::extract(&load("parrots_rgba8.png")).unwrap();

    // Act
    let actual = palette.select_swatches(6);

    // Assert
    let total: f64 = actual.iter().map(Swatch::ratio).sum();
    assert_approx_eq!(total, 1.0, 1e-9);
}
