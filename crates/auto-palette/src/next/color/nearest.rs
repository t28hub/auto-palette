use super::{Color, DeltaE, LinearRgb, Rgb};

/// Finds the color of a palette that looks the closest to a color.
///
/// # Arguments
/// * `rgb` - The color to compare with.
/// * `palette` - The codes to choose from, with their colors. Must not be empty.
///
/// # Returns
/// The code of the closest color, or of the first one when several are equally close.
pub(super) fn find_nearest(rgb: Rgb, palette: impl IntoIterator<Item = (u8, Rgb)>) -> u8 {
    let reference = Color::from_linear_rgb(LinearRgb::from(rgb));
    let (nearest, _) = palette
        .into_iter()
        .map(|(code, candidate)| {
            let sample = Color::from_linear_rgb(LinearRgb::from(candidate));
            (code, DeltaE::Okr2.difference(reference, sample))
        })
        .min_by(|(_, first), (_, second)| first.total_cmp(second))
        .expect("the palette has colors");
    nearest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_nearest() {
        // Arrange
        let rgb = Rgb::new(254, 0, 0);
        let palette = [
            (34, Rgb::new(0, 0, 255)),
            (31, Rgb::new(255, 0, 0)),
            (30, Rgb::new(0, 0, 0)),
        ];

        // Act
        let actual = find_nearest(rgb, palette);

        // Assert
        assert_eq!(actual, 31);
    }

    #[test]
    fn test_find_nearest_equally_close() {
        // Arrange
        let rgb = Rgb::new(255, 0, 0);
        let palette = [(34, Rgb::new(0, 0, 255)), (94, Rgb::new(0, 0, 255))];

        // Act
        let actual = find_nearest(rgb, palette);

        // Assert
        assert_eq!(actual, 34);
    }
}
