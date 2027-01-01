use auto_palette::next::{Effort, ImageRef, Palette, SwatchQuery};
use divan::Bencher;

fn main() {
    divan::main();
}

const IMAGE_PATH: &str = "../../gfx/parrots_rgba8.png";

/// Extracts the palette of a photo, which has more colors to pick from than the largest count.
fn extract_photo() -> Palette {
    let image = image::open(IMAGE_PATH)
        .unwrap_or_else(|error| panic!("Failed to load image: {IMAGE_PATH}: {error:?}"))
        .into_rgba8();
    let (width, height) = image.dimensions();
    let image = ImageRef::from_rgba8(image.as_raw(), width, height)
        .unwrap_or_else(|error| panic!("Failed to create image: {error:?}"));
    Palette::extract(image).unwrap_or_else(|error| panic!("Failed to extract palette: {error:?}"))
}

/// Measures selecting swatches with an effort.
fn bench_effort(bencher: Bencher, count: usize, effort: Effort) {
    let palette = extract_photo();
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
