# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased](https://github.com/t28hub/auto-palette/compare/v0.9.4...HEAD)

### Added

- Add the `ExtractionError`, `SelectionError`, and `UnsupportedError` types, whose `kind()` tells the causes apart. (#255)
- Add `Error::Image`, so `?` converts an `ImageError` into `Error`. (#255)

### Changed

- Raise the minimum supported Rust version from 1.86 to 1.88. (#295)
- Replace `Error::PaletteExtractionError` with `Error::Extraction`, and `Error::SwatchSelectionError` with `Error::Selection`. (#255)
- Merge `Error::UnsupportedAlgorithm` and `Error::UnsupportedTheme` into `Error::Unsupported`. (#255)
- Mark `Error` and `ImageError` as `#[non_exhaustive]`, so a `match` on them needs a wildcard arm. (#255)
- `Error` no longer implements `UnwindSafe` and `RefUnwindSafe`, because `Error::Image` can hold an error from the `image` crate. (#255)
- Make `PaletteBuilder::algorithm` generic, so an inferred argument needs a type, such as `parse::<Algorithm>()`. (#251)
- Pick SNIC seeds by squared distances, as SLIC does, which slightly changes its palettes. (#251)
- Update to Rust edition 2024. (#357)
- Speed up extraction in `@auto-palette/wasm` by about 30 to 40%, which adds about 10 KB to its gzipped size. (#501)
- Refactor the internal segmentation module to use config structs and shared input and error types. (#251, #253)

### Deprecated

### Removed

- Remove the `ImageResult` type alias, use `Result<T, ImageError>` instead. (#255)
- Remove the `assert_approx_eq!` and `assert_color_eq!` macros, use a crate such as `approx` instead. (#494)

### Fixed

- Fix the `@auto-palette/wasm/auto-palette_bg.wasm` export, which pointed to a file that does not exist. (#435)
- Exclude the sources, tests, and build settings from the `@auto-palette/wasm` npm package. (#435)
- Bundle the `LICENSE` file with the `auto-palette` and `auto-palette-cli` crates. (#502)

### Security

- Upgrade Vite and drop `rimraf` to resolve vulnerabilities in npm development dependencies. (#293)
- Upgrade `ws`, an npm development dependency, to fix two denial-of-service vulnerabilities. (#503)

## [v0.9.4](https://github.com/t28hub/auto-palette/compare/v0.9.3...v0.9.4) - 2026-12-28

### Fixed

- Return an error from `Color::from_str` for non-ASCII characters, which caused a panic, and for `+` signs, which were accepted. (#474)

## [v0.9.3](https://github.com/t28hub/auto-palette/compare/v0.9.2...v0.9.3) - 2026-12-26

### Removed

- Remove AVIF, OpenEXR, Radiance HDR, and farbfeld from the CLI. None of them worked before. (#312)

### Fixed

- Stop K-means and SLIC from adding a false black to theme results, or panicking in debug builds. (#253)
- Keep CLI JSON output parseable by sending extraction timing to stderr. (#432)
- Accept grayscale and 16-bit images in the CLI, which used to exit without any message. (#438)
- Report an error instead of panicking when the CLI cannot write its output. (#438)

## [v0.9.2](https://github.com/t28hub/auto-palette/compare/v0.9.1...v0.9.2) - 2025-09-08

### Added

- Add 2D Gaussian function support for improved Theme scoring accuracy. (#217)
- Add color gamut support for better color space handling in `color` module.

### Changed

- Improve KD-tree implementation with better API consistency and comprehensive documentation. (#228, #229)
- Optimize `RadiusSearchStrategy` initial capacity from 32 to 128 for better performance. (#230)
- Enhance sampling algorithms with clearer APIs, better error handling, and improved test coverage. (#227)
- Improve `MatrixView` API clarity and documentation. (#224)
- Enhance math module with improved documentation, safety checks, and comprehensive test coverage. (#225)
- Add `#[inline(always)]` attribute to `DistanceMetric::measure` for improved performance. (#216)

## [v0.9.1](https://github.com/t28hub/auto-palette/compare/v0.9.0...v0.9.1) - 2025-06-15

### Changed

- Update `ClusteringAlgorithm` interface and refactor DBSCAN implementation for better modularity. (#208)
- Update color merge threshold in `to_swatches` to improve color grouping accuracy. (#209)
- Improve swatches selection logic in `find_swatches` and `find_swatches_with_theme` for better palette extraction. (#212)
- Replace `HashMap` and `HashSet` with `FxHashMap` and `FxHashSet` to enhance performance. (#214)

## [v0.9.0](https://github.com/t28hub/auto-palette/compare/v0.8.2...v0.9.0) - 2025-06-04

### Added

- Implement SLIC (Simple Linear Iterative Clustering) algorithm for color palette extraction. (#176)
- Implement SNIC (Simple Non-Iterative Clustering) algorithm for color palette extraction. (#177)
- Implement superpixel-based image segmentation using DBSCAN algorithm. (#199)
- Implement `FastDbscanSegmentation` using DBSCAN++ clustering algorithm. (#200)

### Changed

- Reduce overhead by moving KMeans implementation to the segmentation module. (#197)
- Optimize `KDTreeSearch` for faster neighbor search. (#198)

### Fixed

- Resolve pixel count mismatch with mask filtering. (#193)

## [v0.8.2](https://github.com/t28hub/auto-palette/compare/v0.8.1...v0.8.2) - 2025-05-17

### Fixed

- Fixed a bug where pixels were incorrectly excluded when the filter returned `true`. Pixels are now excluded only when the filter returns `false`. (#189)

## [v0.8.1](https://github.com/t28hub/auto-palette/compare/v0.8.0...v0.8.1) - 2025-05-08

### Changed

- Improve KMeans initialization to use a grid-based algorithm instead of the KMeans++ algorithm, enhancing performance and clustering stability. (#179)

### Fixed

- Ensure compatibility with Rust stable versions by removing unstable `#![feature]` attributes. (#184)

## [v0.8.0](https://github.com/t28hub/auto-palette/compare/v0.7.0...v0.8.0) - 2025-04-28

### Added

- Add diverse sampling algorithms (Farthest, Weighted Farthest, Diversity) to improve swatch selection. (#149)
- Add theme-based palette presets and update the Rust example. (#151)
- Add WebAssembly support via `auto-palette-wasm` npm package (exposes `Palette`, `Swatch`, `Color`). (#158, #157, #155, #154, #152)
- Add bundled TypeScript typings for `JsColor`, `JsPalette`, and `JsSwatch`. (#165, #166)
- Add `PaletteBuilder` for chainable palette extraction (algorithms, filters, swatch limits). (#170)

### Changed

- Replace all `unwrap`/`expect` with `Result` based handling for safety error handling. (#148, #169)
- Optimize palette internals and unified error handling. (#148)
- Adopt Gaussian scoring for theme scoring, improving accuracy and consistency. (#147)

### Deprecated

- Deprecate `Palette::extract_with_algorithm`, use `Palette::builder` instead. (#170)
- Deprecate `Theme::Basic` theme, use `Palette::find_swatches` instead. (#150, #173)

### Fixed

- Fix generated TypeScript definitions for color structs and added regression tests. (#159)

### Security

- Upgrade `axios` to resolve upstream CVEs. (#156)
- Patch Vite `server.fs.deny` traversal vulnerability. (#168)

## [v0.7.0](https://github.com/t28hub/auto-palette/compare/v0.6.0...v0.7.0) - 2025-03-26

### Added

- Accept input directly from the system clipboard. (#140)

### Changed

- Update `find_swatches_with_theme` to use diversity sampling strategies for swatch selection. (#136)
- Refactor the `color` module to improve performance and conversion accuracy. (#141)
- Exclude default features of the `image` crate to reduce dependencies and speed up builds. (#144)

## [v0.6.0](https://github.com/t28hub/auto-palette/compare/v0.5.0...v0.6.0) - 2025-02-15

### Added

- Methods to convert `Color` to and from `ColorInt` (integer representation). (#130)

### Changed

- Upgrade [`rand`](https://github.com/rust-random/rand/releases/tag/0.9.0) and related dependencies to `0.9.0`. (#129)

## [v0.5.0](https://github.com/t28hub/auto-palette/compare/v0.4.0...v0.5.0) - 2024-08-13

### Changed

- Improve the scoring formula and criteria for more accurate color selection. (#83)

## [v0.4.0](https://github.com/t28hub/auto-palette/compare/v0.3.0...v0.4.0) - 2024-06-07

### Added

- Support conversion to `CMYK`, `ANSI16`, and `ANSI256` color formats. (#55, #56, #57, #71)
- `ratio` field in `Swatch`, indicating each color’s proportion in the image. (#66)
- `Theme::Colorful` for vibrant palette selection. (#66)

### Changed

- Improve color-selection criteria and scoring to better match themes. (#66)

## [v0.3.0](https://github.com/t28hub/auto-palette/compare/v0.2.0...v0.3.0) - 2024-05-19

### Added

- Support for `HSL` and `HSV` color spaces. (#34)
- Support for `CIE L*u*v*` color space. (#35)
- Support for `LCH(ab)` and `LCH(uv)` color spaces. (#41)
- Support for `OkLab` and `OkLCh` color spaces. (#42)
- Enable the `image` feature by default for greater flexibility. (#45)

## [v0.2.0](https://github.com/t28hub/auto-palette/compare/v0.1.0...v0.2.0) - 2024-05-09

### Added

- Optional `image` feature to make the `image` crate dependency opt-in.
- `wasm` feature for WebAssembly targets.

### Changed

- `ImageData` now stores a reference to pixel data, improving efficiency.

## [v0.1.1](https://github.com/t28hub/auto-palette/compare/v0.1.0...v0.1.1) - 2024-04-30

### Changed

- Improve default swatch-selection algorithm using swatch population.

### Fixed

- Resolve compilation errors in the `algorithm`, `image_path`, and `image_url` examples.

## [v0.1.0](https://github.com/t28hub/auto-palette/releases/tag/v0.1.0) - 2024-04-29

### Added

- Initial release.
