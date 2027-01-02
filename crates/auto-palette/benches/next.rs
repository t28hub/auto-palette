use auto_palette::next::{Effort, ImageRef, Palette, Segmentation, SwatchQuery};
use divan::Bencher;
use image::RgbaImage;

fn main() {
    divan::main();
}

/// A photo large enough to be scaled down.
const EXTRACTION_IMAGE_PATH: &str = "../../gfx/laura-clugston-pwW2iV9TZao-unsplash.jpg";

/// A photo with more colors to pick from than the largest count.
const SELECTION_IMAGE_PATH: &str = "../../gfx/parrots_rgba8.png";

const SEGMENTATIONS: [Segmentation; 5] = [
    Segmentation::Dbscan,
    Segmentation::KMeans,
    Segmentation::Slic,
    Segmentation::Snic,
    Segmentation::Wu,
];

/// Loads an image as RGBA pixels.
fn load_image(path: &str) -> RgbaImage {
    image::open(path)
        .unwrap_or_else(|error| panic!("Failed to load image: {path}: {error:?}"))
        .into_rgba8()
}

/// Extracts the palette of an image.
fn extract(image: &RgbaImage, segmentation: Segmentation) -> Palette {
    let (width, height) = image.dimensions();
    let image = ImageRef::from_rgba8(image.as_raw(), width, height)
        .unwrap_or_else(|error| panic!("Failed to create image: {error:?}"));
    Palette::extractor()
        .segmentation(segmentation)
        .extract(image)
        .unwrap_or_else(|error| panic!("Failed to extract palette: {error:?}"))
}

#[divan::bench(args = SEGMENTATIONS, sample_count = 10)]
fn bench_extract(bencher: Bencher, segmentation: Segmentation) {
    let image = load_image(EXTRACTION_IMAGE_PATH);
    bencher.bench(|| extract(&image, segmentation));
}

/// Measures selecting swatches with an effort.
fn bench_effort(bencher: Bencher, count: usize, effort: Effort) {
    let palette = extract(&load_image(SELECTION_IMAGE_PATH), Segmentation::default());
    let query = SwatchQuery::new(count).effort(effort);
    bencher.bench(|| palette.select_swatches(query.clone()));
}

#[divan::bench(args = [1, 6, 16, 32, 64])]
fn bench_select_swatches_high_effort(bencher: Bencher, count: usize) {
    bench_effort(bencher, count, Effort::High);
}

#[divan::bench(args = [1, 6, 16, 32, 64])]
fn bench_select_swatches_medium_effort(bencher: Bencher, count: usize) {
    bench_effort(bencher, count, Effort::Medium);
}

#[divan::bench(args = [1, 6, 16, 32, 64])]
fn bench_select_swatches_low_effort(bencher: Bencher, count: usize) {
    bench_effort(bencher, count, Effort::Low);
}
