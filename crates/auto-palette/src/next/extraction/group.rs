use super::segmentation::SegmentId;
use crate::next::{color::Color, image::NormalizedPosition};

/// Segments that people see as the same color, wherever they are in the image.
///
/// It stands for one color of the image, the color of its medoid segment.
#[derive(Debug, Clone)]
pub(crate) struct SegmentGroup {
    /// The numbers of the segments.
    segments: Vec<SegmentId>,
    /// The color of the medoid segment, which stands for every segment of the group.
    color: Color,
    /// The mean centroid of the segments, weighted by their weights.
    centroid: NormalizedPosition,
    /// The number of original pixels of the segments, weighted by their opacity.
    weight: f64,
    /// How much the group stands out, from 0.0 to 1.0.
    saliency: f64,
}

impl SegmentGroup {
    /// Creates a group.
    ///
    /// # Arguments
    /// * `segments` - The numbers of the segments.
    /// * `color` - The color of the medoid segment, which stands for every segment of the group.
    /// * `centroid` - The mean centroid of the segments, weighted by their weights.
    /// * `weight` - The number of original pixels of the segments, weighted by their opacity.
    /// * `saliency` - How much the group stands out, from 0.0 to 1.0.
    ///
    /// # Returns
    /// A group of the given parts.
    #[inline]
    pub(crate) const fn new(
        segments: Vec<SegmentId>,
        color: Color,
        centroid: NormalizedPosition,
        weight: f64,
        saliency: f64,
    ) -> Self {
        Self {
            segments,
            color,
            centroid,
            weight,
            saliency,
        }
    }

    /// Returns the numbers of the segments.
    ///
    /// # Returns
    /// The numbers of the segments, in ascending order.
    #[inline]
    pub(crate) fn segments(&self) -> &[SegmentId] {
        &self.segments
    }

    /// Returns the color.
    ///
    /// # Returns
    /// The color of the medoid segment, which stands for every segment of the group.
    #[inline]
    pub(crate) const fn color(&self) -> Color {
        self.color
    }

    /// Returns the centroid.
    ///
    /// # Returns
    /// The mean centroid of the segments, weighted by their weights.
    #[inline]
    pub(crate) const fn centroid(&self) -> NormalizedPosition {
        self.centroid
    }

    /// Returns the weight.
    ///
    /// # Returns
    /// The number of original pixels of the segments, weighted by their opacity.
    #[inline]
    pub(crate) const fn weight(&self) -> f64 {
        self.weight
    }

    /// Returns the saliency.
    ///
    /// # Returns
    /// How much the group stands out, from 0.0 to 1.0.
    #[inline]
    pub(crate) const fn saliency(&self) -> f64 {
        self.saliency
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::next::testing::color::BLACK;

    #[test]
    fn test_new() {
        // Arrange
        let segments = vec![SegmentId::new(1), SegmentId::new(4)];
        let centroid = NormalizedPosition::new(0.25, 0.75);

        // Act
        let actual = SegmentGroup::new(segments, BLACK, centroid, 12.5, 0.5);

        // Assert
        assert_eq!(actual.segments(), [SegmentId::new(1), SegmentId::new(4)]);
        assert_eq!(actual.color().to_hex_string(), "#000000");
        assert_eq!(actual.centroid(), NormalizedPosition::new(0.25, 0.75));
        assert_eq!(actual.weight(), 12.5);
        assert_eq!(actual.saliency(), 0.5);
    }
}
