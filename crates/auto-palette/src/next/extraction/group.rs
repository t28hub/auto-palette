use super::segmentation::SegmentId;
use crate::next::{color::Color, image::NormalizedPosition};

/// Segments that people see as the same color, wherever they are in the image.
///
/// It stands for one color of the image, the color of its medoid segment.
#[derive(Debug, Clone)]
pub(crate) struct SegmentGroup {
    /// The numbers of the segments, in ascending order.
    pub(crate) segments: Vec<SegmentId>,
    /// The color of the medoid segment, which stands for every segment of the group.
    pub(crate) color: Color,
    /// The mean centroid of the segments, weighted by their weights.
    pub(crate) centroid: NormalizedPosition,
    /// The number of original pixels of the segments, weighted by their opacity.
    pub(crate) weight: f64,
    /// How much the group stands out, from 0.0 to 1.0.
    pub(crate) saliency: f64,
}
