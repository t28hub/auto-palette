# auto-palette

> 🎨 A Rust library for extracting prominent color palettes from images.

[![Build](https://img.shields.io/github/actions/workflow/status/t28hub/auto-palette/ci.yml?style=flat-square)](https://github.com/t28hub/auto-palette/actions/workflows/ci.yml)
[![License](https://img.shields.io/crates/l/auto-palette?style=flat-square)](https://crates.io/crates/auto-palette)
[![Version](https://img.shields.io/crates/v/auto-palette?style=flat-square)](https://crates.io/crates/auto-palette)
[![Docs](https://img.shields.io/docsrs/auto-palette?style=flat-square)](https://docs.rs/auto-palette)
[![MSRV](https://img.shields.io/crates/msrv/auto-palette?style=flat-square)](https://crates.io/crates/auto-palette)
[![Codecov](https://codecov.io/gh/t28hub/auto-palette/graph/badge.svg?token=E1IPqCZP3h)](https://codecov.io/gh/t28hub/auto-palette)
[![CodSpeed](https://img.shields.io/endpoint?url=https://codspeed.io/badge.json)](https://codspeed.io/t28hub/auto-palette)

## Features

<img src="../../gfx/laura-clugston-pwW2iV9TZao-unsplash.jpg" alt="Hot air balloon on blue sky" width="480">

| Theme       | Color Palette                                |
|-------------|----------------------------------------------|
| `(Default)` | ![Default](../../gfx/palettes/default.png)   |
| `Colorful`  | ![Colorful](../../gfx/palettes/colorful.png) |
| `Vivid`     | ![Vivid](../../gfx/palettes/vivid.png)       |
| `Muted`     | ![Muted](../../gfx/palettes/muted.png)       |
| `Light`     | ![Light](../../gfx/palettes/light.png)       |
| `Dark`      | ![Dark](../../gfx/palettes/dark.png)         |

> [!NOTE]
> Photo by <a href="https://unsplash.com/@laurahclugston?utm_content=creditCopyText&utm_medium=referral&utm_source=unsplash">Laura Clugston</a> on <a href="https://unsplash.com/photos/multi-colored-hot-air-balloon-pwW2iV9TZao?utm_content=creditCopyText&utm_medium=referral&utm_source=unsplash">Unsplash</a>

* Extracts prominent colors, each with its position and pixel count.
* Selects colors by theme: `Colorful`, `Vivid`, `Muted`, `Light`, or `Dark`.
* Supports multiple extraction algorithms: `DBSCAN` (default), `DBSCAN++`, `KMeans`, `SLIC`, and `SNIC`.
* Converts colors to `RGB`, `HSL`, `CIE L*a*b*`, `Oklch`, and other color spaces.

## Installation

To use `auto-palette` in your Rust project, add it to your `Cargo.toml`, along with `image` and the image formats you need.

```toml
[dependencies]
auto-palette = "0.9.4"
image        = { version = "0.25", default-features = false, features = ["jpeg"] }
```

> [!NOTE]
> This project is pre-1.0, so minor releases may include breaking changes.

## Usage

Here is a basic example that demonstrates how to extract the color palette and find the prominent colors.

```rust
use auto_palette::{ImageData, Palette};

fn main() {
  // Load the image data from the file
  let image_data = ImageData::load("../../gfx/holly-booth-hLZWGXy5akM-unsplash.jpg").unwrap();

  // Extract the color palette from the image data
  let palette: Palette<f64> = Palette::extract(&image_data).unwrap();
  println!("Extracted {} swatches", palette.len());

  // Find the 5 prominent colors in the palette and print their information
  let swatches = palette.find_swatches(5).unwrap();
  for swatch in swatches {
    println!("Color: {}", swatch.color().to_hex_string());
    println!("Position: {:?}", swatch.position());
    println!("Population: {}", swatch.population());
  }
}
```

For more advanced examples, see the [examples](./examples) directory.

## Documentation

See the full documentation on [docs.rs](https://docs.rs/auto-palette/latest/auto_palette/).

* [`ImageData`](#imagedata)
* [`Palette`](#palette)
* [`Swatch`](#swatch)

### `ImageData`

The `ImageData` struct holds the image from which a color palette is extracted.

* [`ImageData::load`](#imagedata-load)
* [`ImageData::new`](#imagedata-new)

<a id="imagedata-load"></a>

#### `ImageData::load`

Loads image data from a file.  
This method requires the `image` feature, which is enabled by default.  
Enable the features of the `image` crate for the formats you want to load, such as `jpeg` or `png`.

```rust,no_run
use auto_palette::ImageData;

// Load the image data from the file
let image_data = ImageData::load("path/to/image.jpg").unwrap();
```

<a id="imagedata-new"></a>

#### `ImageData::new`

Creates a new instance from the raw image data.  
Each pixel is represented by four consecutive bytes in the order of `R`, `G`, `B`, and `A`.

```rust
use auto_palette::ImageData;

// Create a new instance from the raw image data
let pixels = [
  255, 0, 0, 255,   // Red
  0, 255, 0, 255,   // Green
  0, 0, 255, 255,   // Blue
  255, 255, 0, 255, // Yellow
];
let image_data = ImageData::new(2, 2, &pixels).unwrap();
```

### `Palette`

The `Palette` struct represents the color palette extracted from the `ImageData`.

* [`Palette::extract`](#palette-extract)
* [`Palette::builder`](#palette-extract-with-algorithm)
* [`Palette::find_swatches`](#palette-find-swatches)
* [`Palette::find_swatches_with_theme`](#palette-find-swatches-with-theme)

<a id="palette-extract"></a>

#### `Palette::extract`

Extracts a color palette from the given `ImageData` with the default algorithm (DBSCAN).

```rust,no_run
use auto_palette::{ImageData, Palette};

// Load the image data from the file
let image_data = ImageData::load("path/to/image.jpg").unwrap();

// Extract the color palette from the image data
let palette: Palette<f64> = Palette::extract(&image_data).unwrap();
```

<a id="palette-extract-with-algorithm"></a>

#### `Palette::builder`

Creates a new `PaletteBuilder` instance to customize the palette extraction process.
This method allows you to specify the algorithm, color filter, and other options.

```rust,no_run
use auto_palette::{Algorithm, ImageData, Palette, Rgba};

// Load the image data from the file
let image_data = ImageData::load("path/to/image.jpg").unwrap();
// Extract the color palette from the image data with the specified algorithm
let palette: Palette<f64> = Palette::builder()
    .algorithm(Algorithm::DBSCANpp) // Use DBSCAN++ algorithm for extraction
    .filter(|pixel: &Rgba| pixel[3] >= 64) // Keep only pixels with alpha >= 64
    .max_swatches(128) // Limit the maximum number of swatches to 128
    .build(&image_data) // Build the palette from the image data
    .unwrap();
```

<a id="palette-find-swatches"></a>

#### `Palette::find_swatches`

Finds up to the given number of prominent colors in the palette.  
The returned swatches are sorted by population in descending order.

```rust,no_run
use auto_palette::{ImageData, Palette};

let image_data = ImageData::load("path/to/image.jpg").unwrap();
let palette: Palette<f64> = Palette::extract(&image_data).unwrap();

// Find the 5 prominent colors in the palette
let swatches = palette.find_swatches(5).unwrap();
```

<a id="palette-find-swatches-with-theme"></a>

#### `Palette::find_swatches_with_theme`

Finds up to the given number of prominent colors that match the specified `Theme`.
The supported themes are `Colorful`, `Vivid`, `Muted`, `Light`, and `Dark`.

```rust,no_run
use auto_palette::{ImageData, Palette, Theme};

let image_data = ImageData::load("path/to/image.jpg").unwrap();
let palette: Palette<f64> = Palette::extract(&image_data).unwrap();

// Find the 5 prominent colors in the palette with the specified theme
let swatches = palette.find_swatches_with_theme(5, Theme::Light).unwrap();
```

### `Swatch`

The `Swatch` struct represents a prominent color in the `Palette`, with its position, population, and ratio.

```rust,no_run
use auto_palette::{ImageData, Palette};

let image_data = ImageData::load("path/to/image.jpg").unwrap();
let palette: Palette<f64> = Palette::extract(&image_data).unwrap();

// Find the 5 prominent colors in the palette
let swatches = palette.find_swatches(5).unwrap();

for swatch in swatches {
    // Get the color, position, and population of the swatch
    println!("Color: {:?}", swatch.color());
    println!("Position: {:?}", swatch.position());
    println!("Population: {}", swatch.population());
    println!("Ratio: {}", swatch.ratio());
}
```

> [!TIP]
> The `Color` struct provides various methods to convert the color to different formats, such as `RGB`, `HSL`, and `CIE L*a*b*`.
>
> ```rust
> use auto_palette::color::Color;
>
> let color: Color<f64> = "#5ECBFE".parse().unwrap();
> println!("Hex: {}", color.to_hex_string());
> println!("RGB: {:?}", color.to_rgb());
> println!("HSL: {:?}", color.to_hsl());
> println!("CIE L*a*b*: {:?}", color.to_lab());
> println!("Oklch: {:?}", color.to_oklch());
> ```

## Development

See [CONTRIBUTING](../../CONTRIBUTING.md) for how to set up the project and open a pull request.

## License

This project is distributed under the MIT License. See the [LICENSE](../../LICENSE) file for details.

[![FOSSA Status](https://app.fossa.com/api/projects/custom%2B14538%2Fgithub.com%2Ft28hub%2Fauto-palette.svg?type=large&issueType=license)](https://app.fossa.com/projects/custom%2B14538%2Fgithub.com%2Ft28hub%2Fauto-palette?ref=badge_large&issueType=license)
