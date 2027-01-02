use crate::next::{
    color::{AlphaColor, Color, DeltaE, Oklab},
    image::{ImageBuf, NormalizedPosition},
    math::Vector,
};

/// A weighted point in N dimensions, such as the color and position of a pixel.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Point<const N: usize> {
    /// The coordinates of the point.
    vector: Vector<N>,
    /// How much the point counts in a mean.
    weight: f64,
}

impl<const N: usize> Point<N> {
    /// Creates a point from its coordinates and weight.
    ///
    /// # Arguments
    /// * `vector` - The coordinates of the point.
    /// * `weight` - How much the point counts in a mean.
    ///
    /// # Returns
    /// A point with the given vector and weight.
    #[inline]
    pub(crate) const fn of_vector(vector: Vector<N>, weight: f64) -> Self {
        Self { vector, weight }
    }

    /// Returns whether the point counts for nothing in a mean.
    ///
    /// # Returns
    /// `true` if the weight is zero.
    #[inline]
    pub(crate) fn is_weightless(self) -> bool {
        self.weight == 0.0
    }

    /// Measures the distance to another point.
    ///
    /// # Arguments
    /// * `other` - The point to measure the distance to.
    ///
    /// # Returns
    /// The Euclidean distance between the two points.
    #[inline(always)]
    pub(crate) fn distance(self, other: Self) -> f64 {
        self.vector.distance(other.vector)
    }

    /// Measures the squared distance to another point, which is faster than the distance.
    ///
    /// # Arguments
    /// * `other` - The point to measure the squared distance to.
    ///
    /// # Returns
    /// The square of the Euclidean distance between the two points.
    #[inline(always)]
    pub(crate) fn distance_squared(self, other: Self) -> f64 {
        self.vector.distance_squared(other.vector)
    }

    /// Checks whether another point is within a radius.
    ///
    /// # Arguments
    /// * `other` - The point to check.
    /// * `radius` - The largest distance to `other`, 0.0 or more.
    ///
    /// # Returns
    /// `true` if the distance to `other` is at most `radius`.
    #[inline(always)]
    pub(crate) fn is_within(self, other: Self, radius: f64) -> bool {
        self.distance_squared(other) <= radius * radius
    }

    /// Returns the coordinates of the point.
    ///
    /// # Returns
    /// The coordinates as a vector.
    #[inline]
    pub(crate) const fn vector(self) -> Vector<N> {
        self.vector
    }

    /// Returns the weight with which the point counts in a mean.
    ///
    /// # Returns
    /// How much the point counts in a mean.
    #[inline]
    pub(crate) const fn weight(self) -> f64 {
        self.weight
    }
}

impl Point<3> {
    /// Creates the points of the color of every pixel of an image.
    ///
    /// # Arguments
    /// * `image` - The image to read the pixels from.
    ///
    /// # Returns
    /// The L, a, and b in OKLab, and opacity as the weight of each pixel, row by row.
    pub(crate) fn of_pixels(image: &ImageBuf<AlphaColor<Color>>) -> Vec<Self> {
        image
            .pixels()
            .iter()
            .map(|pixel| Self::of_vector(DeltaE::Ok.embed(pixel.color()), pixel.alpha()))
            .collect()
    }
}

impl Point<5> {
    /// Creates a point from a color, a normalized position, and a weight.
    ///
    /// # Arguments
    /// * `color` - The color.
    /// * `position` - The normalized position in the image.
    /// * `weight` - How much the point counts in a mean.
    ///
    /// # Returns
    /// A point whose vector holds L, a, b in OKLab, x, and y in this order.
    #[inline]
    pub(crate) fn new(color: Color, position: NormalizedPosition, weight: f64) -> Self {
        let Oklab { l, a, b } = color.to_oklab();
        let vector = Vector([l, a, b, position.x(), position.y()]);
        Self::of_vector(vector, weight)
    }

    /// Creates the points of every pixel of an image, with colors and positions scaled.
    ///
    /// # Arguments
    /// * `image` - The image to read the pixels from.
    /// * `scale` - The factors for colors and positions, which weigh them against each other.
    ///
    /// # Returns
    /// The scaled color, scaled position, and opacity as the weight of each pixel, row by row.
    pub(crate) fn of_pixels(image: &ImageBuf<AlphaColor<Color>>, scale: Scale) -> Vec<Self> {
        let size = image.size();
        let pixels = image.pixels();
        (0..pixels.len())
            .map(|index| {
                let pixel = pixels[index];
                let normalized = size.position_of(index).normalize(size);
                let point = Self::new(pixel.color(), normalized, pixel.alpha());
                point.scale(scale)
            })
            .collect()
    }

    /// Copies the point with the color of another point.
    ///
    /// # Arguments
    /// * `other` - The point to take the color from.
    ///
    /// # Returns
    /// The point with the L, a, and b of `other`, and its own position and weight.
    #[inline]
    pub(crate) fn with_color_of(self, other: Self) -> Self {
        let [l, a, b, _, _] = other.vector.0;
        let [_, _, _, x, y] = self.vector.0;
        Self::of_vector(Vector([l, a, b, x, y]), self.weight)
    }

    /// Scales the color and the position of the point.
    ///
    /// # Arguments
    /// * `scale` - The factors for the color and the position.
    ///
    /// # Returns
    /// The point with the same weight, and the color and the position times their factors.
    #[inline]
    fn scale(self, scale: Scale) -> Self {
        let [l, a, b, x, y] = self.vector.0;
        let Scale { color, position } = scale;
        let vector = Vector([l * color, a * color, b * color, x * position, y * position]);
        Self::of_vector(vector, self.weight)
    }

    /// Returns the normalized position.
    ///
    /// # Returns
    /// The x and y values as a normalized position.
    ///
    /// # Panics
    /// Panics if a scale has moved the position outside 0.0 to 1.0.
    #[inline]
    pub(crate) fn normalized_position(self) -> NormalizedPosition {
        let [_, _, _, x, y] = self.vector.0;
        NormalizedPosition::new(x, y)
    }
}

/// The factors for the color and the position of a point, which weigh them against each other.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Scale {
    /// The factor for L, a, and b.
    pub(crate) color: f64,
    /// The factor for x and y.
    pub(crate) position: f64,
}

impl Scale {
    /// Creates a scale from a color factor and a position factor.
    ///
    /// # Arguments
    /// * `color` - The factor for L, a, and b.
    /// * `position` - The factor for x and y.
    ///
    /// # Returns
    /// A scale with the given `color` and `position` factors.
    #[inline]
    pub(crate) const fn new(color: f64, position: f64) -> Self {
        Self { color, position }
    }
}

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;
    use rstest::rstest;

    use super::*;
    use crate::next::testing::{
        color::{BLACK, WHITE, color},
        extraction::{image, point, point_from_color, weightless_point_from_color},
    };

    /// The scale that keeps colors and positions as they are.
    const UNSCALED: Scale = Scale::new(1.0, 1.0);

    #[test]
    fn test_of_pixels_without_position() {
        // Arrange
        let image = image(&[[Some(color(0.5, 0.1, -0.1)), None]]);

        // Act
        let actual = Point::<3>::of_pixels(&image);

        // Assert
        assert_eq!(actual.len(), 2);
        assert_eq!(actual[0].vector(), Vector([0.5, 0.1, -0.1]));
        assert_eq!(actual[0].weight(), 1.0);
        assert_eq!(actual[1].weight(), 0.0);
    }

    #[test]
    fn test_of_pixels_reads_color_position_and_opacity() {
        // Arrange
        let image = image(&[[Some(BLACK), Some(WHITE)]]);

        // Act
        let actual = Point::<5>::of_pixels(&image, UNSCALED);

        // Assert: the white pixel.
        let [lightness, ..] = actual[1].vector().0;
        assert_abs_diff_eq!(lightness, 1.0, epsilon = 1e-6);
        assert_eq!(
            actual[1].normalized_position(),
            NormalizedPosition::new(0.75, 0.25)
        );
        assert_eq!(actual[1].weight(), 1.0);
    }

    #[test]
    fn test_of_pixels() {
        // Arrange
        let image = image(&[[Some(BLACK), None]]);

        // Act
        let actual = Point::<5>::of_pixels(&image, UNSCALED);

        // Assert: one point per pixel, in row order.
        let weights: Vec<f64> = actual.iter().map(|point| point.weight()).collect();
        assert_eq!(weights, [1.0, 0.0]);
    }

    #[test]
    fn test_new() {
        // Act
        let actual = Point::new(
            color(0.5, 0.1, -0.1),
            NormalizedPosition::new(0.3, 0.4),
            1.0,
        );

        // Assert: L, a, b, x, and y in order.
        assert_eq!(actual.vector(), Vector([0.5, 0.1, -0.1, 0.3, 0.4]));
    }

    #[test]
    fn test_is_weightless_without_weight() {
        // Arrange
        let point = weightless_point_from_color(BLACK);

        // Act
        let actual = point.is_weightless();

        // Assert
        assert!(actual);
    }

    #[test]
    fn test_is_weightless_with_weight() {
        // Arrange
        let point = point_from_color(BLACK);

        // Act
        let actual = point.is_weightless();

        // Assert
        assert!(!actual);
    }

    #[test]
    fn test_scale() {
        // Arrange
        let point = Point::new(
            color(0.5, 0.1, -0.1),
            NormalizedPosition::new(0.3, 0.4),
            1.0,
        );
        let scale = Scale::new(2.0, 0.5);

        // Act
        let actual = point.scale(scale);

        // Assert
        assert_eq!(actual.vector(), Vector([1.0, 0.2, -0.2, 0.15, 0.2]));
    }

    #[test]
    fn test_distance() {
        // Arrange
        let point = Point::new(BLACK, NormalizedPosition::new(0.0, 0.0), 1.0);
        let other = Point::new(WHITE, NormalizedPosition::new(0.3, 0.4), 1.0);

        // Act
        let actual = point.distance(other);

        // Assert
        // The square root of 1.0 in color plus 0.25 in position.
        assert_abs_diff_eq!(actual, 1.25_f64.sqrt(), epsilon = 1e-6);
    }

    #[test]
    fn test_distance_squared() {
        // Arrange
        let point = Point::new(BLACK, NormalizedPosition::new(0.0, 0.0), 1.0);
        let other = Point::new(WHITE, NormalizedPosition::new(0.3, 0.4), 1.0);

        // Act
        let actual = point.distance_squared(other);

        // Assert
        // 1.0 in color plus 0.25 in position.
        assert_abs_diff_eq!(actual, 1.25, epsilon = 1e-6);
    }

    #[rstest]
    #[case::inside(0.75, true)]
    #[case::on_boundary(0.5, true)]
    #[case::outside(0.25, false)]
    fn test_is_within(#[case] radius: f64, #[case] expected: bool) {
        // Arrange
        let other = point([0.5, 0.0], 1.0);
        let point = point([0.0, 0.0], 1.0);

        // Act
        let actual = point.is_within(other, radius);

        // Assert
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_with_color_of() {
        // Arrange
        let point = point([0.5, 0.1, -0.1, 0.3, 0.4], 0.0);
        let other = point_from_color(color(0.8, -0.2, 0.2));

        // Act
        let actual = point.with_color_of(other);

        // Assert
        assert_eq!(actual.vector(), Vector([0.8, -0.2, 0.2, 0.3, 0.4]));
        assert_eq!(actual.weight(), 0.0);
    }

    #[test]
    fn test_normalized_position() {
        // Arrange
        let point = point([0.5, 0.1, -0.1, 0.3, 0.4], 1.0);

        // Act
        let actual = point.normalized_position();

        // Assert
        assert_eq!(actual, NormalizedPosition::new(0.3, 0.4));
    }

    #[test]
    #[should_panic(expected = "a normalized position needs values from 0.0 to 1.0")]
    fn test_normalized_position_panics_when_scaled_outside() {
        // Arrange: x scaled by 2.0 from 0.75.
        let point = point([0.5, 0.0, 0.0, 1.5, 0.5], 1.0);

        // Act
        let _ = point.normalized_position();
    }
}
