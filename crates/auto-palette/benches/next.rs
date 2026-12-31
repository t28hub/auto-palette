use auto_palette::next::{ImageRef, Palette};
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

#[divan::bench(args = [6, 16, 32, 64])]
fn bench_select_swatches(bencher: Bencher, count: usize) {
    let palette = extract_photo();
    bencher.bench(|| palette.select_swatches(count));
}
