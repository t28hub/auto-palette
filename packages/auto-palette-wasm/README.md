# `@auto-palette/wasm`

> 🎨 WebAssembly bindings for [`auto-palette`](https://crates.io/crates/auto-palette), a library for extracting prominent color palettes from images.

This package works in browsers and Node.js.

## Installation

This package is not yet published to npm. Clone the repository and build the package:

```sh
just setup
just build-wasm
```

Then install it from the local folder in your project:

```sh
npm install --install-links path/to/auto-palette/packages/auto-palette-wasm
```

## Usage

Call `initialize` once with the WebAssembly module, then pass an `ImageData` to `Palette.extract`.

### Browser

Serve `@auto-palette/wasm/auto-palette_bg.wasm` with your app, and set `wasmUrl` to its URL.

```js
import { initialize, Palette } from '@auto-palette/wasm';

await initialize(fetch(wasmUrl));

const image = new Image();
image.src = '/path/to/image.jpg';
await image.decode();

const canvas = document.createElement('canvas');
canvas.width = image.naturalWidth;
canvas.height = image.naturalHeight;
const context = canvas.getContext('2d');
context.drawImage(image, 0, 0);

const palette = Palette.extract(context.getImageData(0, 0, canvas.width, canvas.height));
for (const swatch of palette.findSwatches(5)) {
  console.log(swatch.color.toHexString(), swatch.position, swatch.population);
}
```

### Node.js

This example reads the image with [`@napi-rs/canvas`](https://www.npmjs.com/package/@napi-rs/canvas).

```js
import { readFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { initialize, Palette } from '@auto-palette/wasm';
import { createCanvas, loadImage } from '@napi-rs/canvas';

const require = createRequire(import.meta.url);
await initialize(await readFile(require.resolve('@auto-palette/wasm/auto-palette_bg.wasm')));

const image = await loadImage('path/to/image.jpg');
const context = createCanvas(image.width, image.height).getContext('2d');
context.drawImage(image, 0, 0);

const palette = Palette.extract(context.getImageData(0, 0, image.width, image.height));
for (const swatch of palette.findSwatches(5)) {
  console.log(swatch.color.toHexString(), swatch.position, swatch.population);
}
```

### Options

* `Palette.extract(image, algorithm)` accepts `dbscan` (default), `dbscan++`, `kmeans`, `slic`, or `snic`.
* `palette.findSwatches(n, theme)` accepts `colorful`, `vivid`, `muted`, `light`, or `dark`.

## License

This project is distributed under the MIT License. See the [LICENSE](https://github.com/t28hub/auto-palette/blob/main/LICENSE) file for details.
