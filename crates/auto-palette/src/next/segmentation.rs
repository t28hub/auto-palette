/// An algorithm that groups similar pixels of an image into segments.
///
/// The colors of a palette come from the segments.
///
/// # Examples
/// ```
/// use auto_palette::next::{ImageRef, Palette, Segmentation};
///
/// // A red pixel beside a blue one.
/// let pixels = [255, 0, 0, 255, 0, 0, 255, 255];
/// let image = ImageRef::from_rgba8(&pixels, 2, 1)?;
///
/// let palette = Palette::builder()
///     .segmentation(Segmentation::Slic)
///     .extract(image)?;
/// assert_eq!(palette.len(), 2);
/// # Ok::<(), auto_palette::next::Error>(())
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Segmentation {
    /// Density-Based Spatial Clustering of Applications with Noise.
    ///
    /// Fast, but can miss the smallest areas of color.
    Dbscan,
    /// K-means clustering.
    ///
    /// The slowest, but finds the smallest areas of color.
    KMeans,
    /// Simple Linear Iterative Clustering.
    ///
    /// Fast, and finds smaller areas of color than SNIC.
    Slic,
    /// Simple Non-Iterative Clustering.
    ///
    /// Fast, but can miss small areas of color.
    #[default]
    Snic,
}
