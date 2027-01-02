# `auto-palette-cli`

> 🎨 A CLI tool for extracting prominent color palettes from images, built on the [`auto-palette`](https://crates.io/crates/auto-palette) library.

[![Build](https://img.shields.io/github/actions/workflow/status/t28hub/auto-palette/ci.yml?style=flat-square)](https://github.com/t28hub/auto-palette/actions/workflows/ci.yml)
[![License](https://img.shields.io/crates/l/auto-palette-cli?style=flat-square)](https://crates.io/crates/auto-palette-cli)
[![Version](https://img.shields.io/crates/v/auto-palette-cli?style=flat-square)](https://crates.io/crates/auto-palette-cli)
[![MSRV](https://img.shields.io/crates/msrv/auto-palette-cli?style=flat-square)](https://crates.io/crates/auto-palette-cli)

## Features

- Extracts prominent colors from an image file or the clipboard.
- Selects colors by theme: `colorful`, `vivid`, `muted`, `light`, or `dark`.
- Supports multiple extraction algorithms: `dbscan` (default), `dbscan++`, `kmeans`, `slic`, and `snic`.
- Prints colors as `hex` (default), `rgb`, `cmyk`, `hsl`, `hsv`, `lab`, `luv`, `lchab`, `lchuv`, `oklab`, `oklch`, or `xyz`.
- Writes the results as `text` (default), `table`, or `json`.

## Installation

```sh
cargo install auto-palette-cli
```

## Quick Start

Extract a 5-color palette from an image:

```sh
auto-palette path/to/your_image.jpg
```

Extract 5 colors with the `dbscan++` algorithm and the `vivid` theme, and print them as RGB values in a table:

```sh
auto-palette path/to/your_image.jpg -n 5 -a dbscan++ -t vivid -c rgb -o table
```

Extract a color palette from an image on the clipboard:

```sh
auto-palette --clipboard
```

## Usage

```sh
$ auto-palette -h
🎨 A CLI tool for extracting prominent color palettes from images.

Usage: auto-palette [OPTIONS] [PATH]

Arguments:
  [PATH]  Path to the image file, or supply --clipboard

Options:
  -a, --algorithm <ALGORITHM>   Extraction algorithm [default: dbscan] [possible values: dbscan, dbscan++, kmeans, slic, snic]
  -t, --theme <THEME>           Swatch theme [possible values: colorful, vivid, muted, light, dark]
  -n, --count <N>               Number of swatches [default: 5]
  -c, --color-space <SPACE>     Output color space [default: hex] [possible values: hex, rgb, cmyk, hsl, hsv, lab, luv, lchab, lchuv, oklab, oklch, xyz]
  -o, --output-format <FORMAT>  Output format [default: text] [possible values: json, text, table]
      --no-resize               Extract colors from the original image without resizing it
      --clipboard               Read the image from the clipboard instead of a file
  -h, --help                    Print help (see more with '--help')
  -V, --version                 Print version
```

## Examples

### Basic usage

Extract a color palette with the default options:

```sh
$ auto-palette path/to/your_image.jpg
   #EB3739 (82, 293) 7751
   #A24F01 (114, 129) 132 
   #FB9C04 (96, 155) 112 
   #D25A6E (58, 228) 20  
   #8DA502 (94, 84) 16  
```

### Advanced usage

Extract 6 colors with the `vivid` theme, and print them as RGB values in a table:

```sh
$ auto-palette path/to/your_image.jpg -t vivid -n 6 -c rgb -o table
+---+--------------------+------------+------------+
| # | Color              | Position   | Population |
+---+--------------------+------------+------------+
| 1 | RGB(221, 226, 222) | (104, 96)  |       6778 |
| 2 | RGB(3, 144, 149)   | (114, 201) |       5476 |
| 3 | RGB(23, 37, 36)    | (120, 300) |       4300 |
| 4 | RGB(36, 88, 131)   | (183, 145) |       1348 |
| 5 | RGB(254, 29, 44)   | (183, 190) |        779 |
| 6 | RGB(253, 213, 116) | (25, 158)  |        567 |
+---+--------------------+------------+------------+
```

## Development

### Building

```sh
cargo run -- {image_path}
```

### Testing

```sh
cargo nextest run --tests --all-features --package auto-palette-cli
```

## License

This project is distributed under the MIT License. See the [LICENSE](../../LICENSE) file for details.
