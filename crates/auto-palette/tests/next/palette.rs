#![cfg(all(feature = "unstable-next", feature = "image-0_25"))]

use std::path::Path;

use approx::assert_abs_diff_eq;
use auto_palette::next::{Effort, Mood, Palette, Segmentation, Swatch, SwatchQuery};
use image::{GenericImageView, RgbaImage};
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
fn test_extract_equal_colors_from_same_image() {
    // Arrange
    let image = load("colors/red.png");

    // Act
    let first = Palette::extract(&image).unwrap();
    let second = Palette::extract(&image).unwrap();

    // Assert
    let first_color = first.swatches()[0].color();
    let second_color = second.swatches()[0].color();
    assert_eq!(first_color, second_color);
}

#[test]
fn test_extract_unequal_colors_from_different_images() {
    // Arrange
    let red_image = load("colors/red.png");
    let blue_image = load("colors/blue.png");

    // Act
    let red = Palette::extract(&red_image).unwrap();
    let blue = Palette::extract(&blue_image).unwrap();

    // Assert
    let red_color = red.swatches()[0].color();
    let blue_color = blue.swatches()[0].color();
    assert_ne!(red_color, blue_color);
}

#[test]
fn test_extract_equal_swatches_from_same_image() {
    // Arrange
    let image = load("colors/red.png");

    // Act
    let first = Palette::extract(&image).unwrap();
    let second = Palette::extract(&image).unwrap();

    // Assert
    assert_eq!(first.swatches(), second.swatches());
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
fn test_extract_opaque_color_among_faint_pixels() {
    // Arrange
    // Opaque orange lines, one column in four, on faint black.
    let image = load("shapes/orange_lines_on_faint_black_background.png");

    // Act
    let actual = Palette::extract(&image).unwrap();

    // Assert
    assert_eq!(actual.swatches()[0].color().to_hex_string(), "#ff8000");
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
#[case::wu(Segmentation::Wu)]
fn test_extract_flag_colors_with_segmentation(#[case] segmentation: Segmentation) {
    // Arrange
    let image = load("flags/za.png");
    let extractor = Palette::extractor().segmentation(segmentation);

    // Act
    let actual = extractor.extract(&image).unwrap();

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
#[case::dbscan(Segmentation::Dbscan, "flags/my.png", "#ffcc00")]
#[case::kmeans(Segmentation::KMeans, "flags/np.png", "#003893")]
#[case::slic(Segmentation::Slic, "flags/uk.png", "#ffffff")]
#[case::snic(Segmentation::Snic, "flags/uk.png", "#ffffff")]
#[case::wu(Segmentation::Wu, "flags/uk.png", "#ffffff")]
fn test_extract_flag_position_away_from_edge<P>(
    #[case] segmentation: Segmentation,
    #[case] path: P,
    #[case] color: &str,
) where
    P: AsRef<Path>,
{
    // Arrange
    let image = load(path);
    let extractor = Palette::extractor().segmentation(segmentation);

    // Act
    let actual = extractor.extract(&image).unwrap();

    // Assert
    let swatches = actual.select_swatches(6);
    let position = find_swatch(&swatches, color).position();
    let window = image.view(position.x - 1, position.y - 1, 3, 3);
    for (_, _, pixel) in window.pixels() {
        let [r, g, b, _] = pixel.0;
        assert_eq!(format!("#{r:02x}{g:02x}{b:02x}"), color);
    }
}

#[rstest]
#[case::dark(Mood::DARK, &["#2e2f27", "#49602d", "#4e625a", "#645b45", "#6e2a22", "#71704e"])]
#[case::light(Mood::LIGHT, &["#ce9297", "#d2ceb1", "#d4c9d8", "#dfabb0", "#e8c6bc", "#f8f4dc"])]
#[case::muted(Mood::MUTED, &["#2e2f27", "#53848f", "#645b45", "#698e4a", "#8b3730", "#b4b591"])]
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
#[case::high(Effort::High, &["#2e2f27", "#49602d", "#4e625a", "#645b45", "#6e2a22", "#71704e"])]
#[case::medium(Effort::Medium, &["#2e2f27", "#49602d", "#4e625a", "#645b45", "#6e2a22", "#71704e"])]
#[case::low(Effort::Low, &["#2e2f27", "#4e625a", "#504f38", "#50672c", "#696249", "#6e2a22"])]
fn test_select_swatches_with_effort(#[case] effort: Effort, #[case] expected: &[&str]) {
    // Arrange
    let palette = Palette::extract(&load("parrots_rgba8.png")).unwrap();
    let query = SwatchQuery::new(6).mood(Mood::DARK).effort(effort);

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

#[rstest]
#[case::dbscan(Segmentation::Dbscan)]
#[case::kmeans(Segmentation::KMeans)]
#[case::slic(Segmentation::Slic)]
#[case::snic(Segmentation::Snic)]
#[case::wu(Segmentation::Wu)]
fn test_extract_position_in_widest_area_of_color(#[case] segmentation: Segmentation) {
    // Arrange
    // A black line above a black square, with (150, 150) at the center of the square.
    let image = load("shapes/black_line_and_square.png");
    let extractor = Palette::extractor().segmentation(segmentation);

    // Act
    let actual = extractor.extract(&image).unwrap();

    // Assert
    let position = find_swatch(actual.swatches(), "#000000").position();
    assert_eq!((position.x, position.y), (150, 150));
}

#[test]
fn test_extract_position_on_visible_pixel() {
    // Arrange
    // An opaque line on a faint background of the same color.
    let image = load("shapes/line_on_faint_background.png");

    // Act
    let actual = Palette::extract(&image).unwrap();

    // Assert
    let position = find_swatch(actual.swatches(), "#000000").position();
    let pixel = image.get_pixel(position.x, position.y);
    assert_eq!(pixel.0, [0, 0, 0, 255]);
}

#[test]
fn test_extract_position_away_from_isolated_pixel() {
    // Arrange
    // A translucent square, with (125, 125) at the center, and one opaque pixel of the same color.
    let image = load("shapes/translucent_square_and_opaque_pixel.png");

    // Act
    let actual = Palette::extract(&image).unwrap();

    // Assert
    let position = find_swatch(actual.swatches(), "#000000").position();
    assert_eq!((position.x, position.y), (125, 125));
}

#[test]
fn test_extract_position_on_nearest_of_mixed_colors() {
    // Arrange
    // A checkerboard of two grays, which mix into one segment, beside a rectangle of the lighter.
    let image = load("shapes/checkerboard_and_rectangle.png");

    // Act
    let actual = Palette::extract(&image).unwrap();

    // Assert
    let position = find_swatch(actual.swatches(), "#868686").position();
    let pixel = image.get_pixel(position.x, position.y);
    assert_eq!(pixel.0, [130, 130, 130, 255]);
}

#[test]
fn test_extract_position_in_widest_area_of_similar_color() {
    // Arrange
    // A black line above a smaller square of almost black, with (128, 128) at the center.
    let image = load("shapes/black_line_and_near_black_square.png");

    // Act
    let actual = Palette::extract(&image).unwrap();

    // Assert
    let position = find_swatch(actual.swatches(), "#000000").position();
    assert_eq!((position.x, position.y), (128, 128));
}

#[test]
fn test_extract_position_scaled_by_fraction() {
    // Arrange
    // A white column 2 on a transparent image, one column too wide to stay unscaled.
    let image = load("shapes/white_column.png");

    // Act
    let actual = Palette::extract(&image).unwrap();

    // Assert
    assert_eq!(actual.swatches()[0].position().x, 2);
}

#[test]
fn test_extract_ratio_scaled_by_fraction() {
    // Arrange
    // Black columns 0 and 1 and a white column 256 on a transparent image, one column too wide to
    // stay unscaled, so that only the black columns share a scaled column.
    let image = load("shapes/black_and_white_columns.png");

    // Act
    let actual = Palette::extract(&image).unwrap();

    // Assert
    let swatches = actual.swatches();
    assert_eq!(swatches.len(), 2);
    assert_eq!(swatches[0].color().to_hex_string(), "#000000");
    assert_abs_diff_eq!(swatches[0].ratio(), 2.0 / 3.0, epsilon = 1e-9);
    assert_abs_diff_eq!(swatches[1].ratio(), 1.0 / 3.0, epsilon = 1e-9);
}

#[test]
fn test_select_swatches_ratios_sum_to_one() {
    // Arrange
    let palette = Palette::extract(&load("parrots_rgba8.png")).unwrap();

    // Act
    let actual = palette.select_swatches(6);

    // Assert
    let total: f64 = actual.iter().map(Swatch::ratio).sum();
    assert_abs_diff_eq!(total, 1.0, epsilon = 1e-9);
}
