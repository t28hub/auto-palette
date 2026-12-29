use super::color::BLACK;
use crate::next::{
    color::{AlphaColor, Color},
    extraction::{Point, Segment},
    image::{ImageBuf, NormalizedPosition, Size},
    math::Vector,
};

/// Creates an image from rows of colors, with `None` for a transparent pixel.
///
/// # Arguments
/// * `rows` - The colors of the pixels, row by row.
///
/// # Returns
/// The image with opaque pixels of the given colors.
pub(crate) fn image<const W: usize>(rows: &[[Option<Color>; W]]) -> ImageBuf<AlphaColor<Color>> {
    let pixels = rows
        .iter()
        .flatten()
        .map(|color| match color {
            Some(color) => AlphaColor::opaque(*color),
            None => AlphaColor::transparent(BLACK),
        })
        .collect();
    let width = u32::try_from(W).expect("the width fits in `u32`");
    let height = u32::try_from(rows.len()).expect("the height fits in `u32`");
    ImageBuf::new(Size::new(width, height), pixels)
}

/// Creates a point at coordinates.
///
/// # Arguments
/// * `coordinates` - The coordinates of the point.
/// * `weight` - How much the point counts in a mean.
///
/// # Returns
/// The point at `coordinates` with `weight`.
pub(crate) fn point<const N: usize>(coordinates: [f64; N], weight: f64) -> Point<N> {
    Point::of_vector(Vector(coordinates), weight)
}

/// Creates a point of a color at the origin with weight 1.0.
///
/// # Arguments
/// * `color` - The color of the point.
///
/// # Returns
/// The point of `color` at the origin, counting fully in a mean.
pub(crate) fn point_from_color(color: Color) -> Point<5> {
    Point::new(color, NormalizedPosition::new(0.0, 0.0), 1.0)
}

/// Creates a point of a color at the origin with weight 0.0.
///
/// # Arguments
/// * `color` - The color of the point.
///
/// # Returns
/// The point of `color` at the origin, counting for nothing in a mean.
pub(crate) fn weightless_point_from_color(color: Color) -> Point<5> {
    Point::new(color, NormalizedPosition::new(0.0, 0.0), 0.0)
}

/// Creates a segment of a color at the image center.
///
/// # Arguments
/// * `color` - The color of the segment.
/// * `weight` - The weight of the segment.
///
/// # Returns
/// The segment of `color` at the image center, with no radial distance.
pub(crate) fn segment(color: Color, weight: f64) -> Segment {
    Segment::new(color, NormalizedPosition::new(0.5, 0.5), weight, 0.0)
}

/// Clusters items the textbook way, comparing every pair of clusters before each merge.
///
/// # Arguments
/// * `count` - The number of items.
/// * `threshold` - The distance at or above which two clusters stay apart.
/// * `measure` - The distance between two clusters, from their items.
///
/// # Returns
/// The items of each cluster in ascending order, in the order of their first item.
pub(crate) fn cluster_naively(
    count: usize,
    threshold: f64,
    measure: impl Fn(&[usize], &[usize]) -> f64,
) -> Vec<Vec<usize>> {
    let mut clusters: Vec<Vec<usize>> = (0..count).map(|index| vec![index]).collect();
    while merge_closest_naively(threshold, &measure, &mut clusters) {}
    clusters
}

/// Merges the closest pair of clusters, if it is under the threshold.
///
/// # Arguments
/// * `threshold` - The distance at or above which two clusters stay apart.
/// * `measure` - The distance between two clusters, from their items.
/// * `clusters` - The items of each cluster.
///
/// # Returns
/// `true` if a pair was merged.
fn merge_closest_naively(
    threshold: f64,
    measure: &impl Fn(&[usize], &[usize]) -> f64,
    clusters: &mut Vec<Vec<usize>>,
) -> bool {
    // The closest pair under the threshold, the first one on a tie.
    let mut smallest = threshold;
    let mut lower = 0;
    let mut upper = 0;
    for first in 0..clusters.len() {
        for second in first + 1..clusters.len() {
            let distance = measure(&clusters[first], &clusters[second]);
            if distance < smallest {
                smallest = distance;
                lower = first;
                upper = second;
            }
        }
    }
    if smallest >= threshold {
        return false;
    }

    let merged = clusters.remove(upper);
    clusters[lower].extend(merged);
    clusters[lower].sort_unstable();
    true
}
