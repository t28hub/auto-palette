# auto-palette

> 🎨 `auto-palette` extracts prominent color palettes from images. It is available as a Rust library and CLI tool, with WebAssembly bindings.

[![Build](https://img.shields.io/github/actions/workflow/status/t28hub/auto-palette/ci.yml?style=flat-square)](https://github.com/t28hub/auto-palette/actions/workflows/ci.yml)
[![License](https://img.shields.io/crates/l/auto-palette?style=flat-square)](https://crates.io/crates/auto-palette)
[![Version](https://img.shields.io/crates/v/auto-palette?style=flat-square)](https://crates.io/crates/auto-palette)
[![Docs](https://img.shields.io/docsrs/auto-palette?style=flat-square)](https://docs.rs/auto-palette)
[![MSRV](https://img.shields.io/crates/msrv/auto-palette?style=flat-square)](https://crates.io/crates/auto-palette)
[![Codecov](https://codecov.io/gh/t28hub/auto-palette/graph/badge.svg?token=E1IPqCZP3h)](https://codecov.io/gh/t28hub/auto-palette)
[![CodSpeed](https://img.shields.io/endpoint?url=https://codspeed.io/badge.json)](https://codspeed.io/t28hub/auto-palette)

## Features

<img src="gfx/laura-clugston-pwW2iV9TZao-unsplash.jpg" alt="Hot air balloon on blue sky" width="480">

| Theme       | Color Palette                          |
|-------------|----------------------------------------|
| `(Default)` | ![Default](gfx/palettes/default.png)   |
| `Colorful`  | ![Colorful](gfx/palettes/colorful.png) |
| `Vivid`     | ![Vivid](gfx/palettes/vivid.png)       |
| `Muted`     | ![Muted](gfx/palettes/muted.png)       |
| `Light`     | ![Light](gfx/palettes/light.png)       |
| `Dark`      | ![Dark](gfx/palettes/dark.png)         |

> [!NOTE]
> Photo by <a href="https://unsplash.com/@laurahclugston?utm_content=creditCopyText&utm_medium=referral&utm_source=unsplash">Laura Clugston</a> on <a href="https://unsplash.com/photos/multi-colored-hot-air-balloon-pwW2iV9TZao?utm_content=creditCopyText&utm_medium=referral&utm_source=unsplash">Unsplash</a>

* Extracts prominent colors, each with its position and pixel count.
* Selects colors by theme: `Colorful`, `Vivid`, `Muted`, `Light`, or `Dark`.
* Supports multiple extraction algorithms: `DBSCAN` (default), `DBSCAN++`, `KMeans`, `SLIC`, and `SNIC`.
* Converts colors to `RGB`, `HSL`, `CIE L*a*b*`, `Oklch`, and other color spaces.

## Packages

| Package                                            | Description                                   | Status                                                 |
|----------------------------------------------------|-----------------------------------------------|--------------------------------------------------------|
| [`auto-palette`](crates/auto-palette)              | Rust library                                  | [crates.io](https://crates.io/crates/auto-palette)     |
| [`auto-palette-cli`](crates/auto-palette-cli)      | CLI tool                                      | [crates.io](https://crates.io/crates/auto-palette-cli) |
| [`@auto-palette/wasm`](packages/auto-palette-wasm) | WebAssembly bindings for browsers and Node.js | Not yet published to npm                               |

> [!NOTE]
> This project is pre-1.0, so minor releases may include breaking changes.

## Rust Library

To use `auto-palette` in your Rust project, add it to your `Cargo.toml`, along with `image` and the image formats you need.

```toml
[dependencies]
auto-palette = "0.9.4"
image        = { version = "0.25", default-features = false, features = ["jpeg"] }
```

Then extract a palette and find the 5 prominent colors:

```rust
use auto_palette::{ImageData, Palette};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load the image data from the file
    let image_data = ImageData::load("path/to/image.jpg")?;

    // Extract the color palette from the image data
    let palette: Palette<f64> = Palette::extract(&image_data)?;

    // Find the 5 prominent colors in the palette and print their information
    for swatch in palette.find_swatches(5)? {
        println!("Color: {}", swatch.color().to_hex_string());
        println!("Position: {:?}", swatch.position());
        println!("Population: {}", swatch.population());
    }
    Ok(())
}
```

See the [library README](crates/auto-palette/README.md) for algorithms, filters, and themes, the [examples](crates/auto-palette/examples) for complete programs, and [docs.rs](https://docs.rs/auto-palette) for the API reference.

## CLI Tool

Install the CLI with Cargo:

```sh
cargo install auto-palette-cli
```

Then pass it an image:

```sh
$ auto-palette-cli path/to/your_image.jpg --count 6 --color-space rgb --output-format table
+---+-------------------+------------+------------+
| # | Color             | Position   | Population |
+---+-------------------+------------+------------+
| 1 | RGB(94, 203, 254) | (343, 222) |      34298 |
| 2 | RGB(219, 14, 33)  | (33, 209)  |       1828 |
| 3 | RGB(1, 46, 83)    | (145, 56)  |       1676 |
| 4 | RGB(2, 40, 19)    | (67, 214)  |        848 |
| 5 | RGB(208, 195, 84) | (184, 17)  |        672 |
| 6 | RGB(192, 10, 98)  | (191, 109) |        672 |
+---+-------------------+------------+------------+
Extracted 119 swatch(es) in 0.120 seconds
```

See the [CLI README](crates/auto-palette-cli/README.md) for all options.

## Contributing

Contributions are welcome! See [CONTRIBUTING](CONTRIBUTING.md) for how to set up the project and open a pull request.
By participating in this project, you agree to abide by its [Code of Conduct](CODE_OF_CONDUCT.md).

## Security

**Please do not report security vulnerabilities in public issues or pull requests.**
Follow the [Security Policy](SECURITY.md) to report them privately.

## License

This project is distributed under the MIT License. See the [LICENSE](LICENSE) file for details.

[![FOSSA Status](https://app.fossa.com/api/projects/custom%2B14538%2Fgithub.com%2Ft28hub%2Fauto-palette.svg?type=large&issueType=license)](https://app.fossa.com/projects/custom%2B14538%2Fgithub.com%2Ft28hub%2Fauto-palette?ref=badge_large&issueType=license)
