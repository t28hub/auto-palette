---
id: package-manifests
name: Package manifests
paths:
  - "**/Cargo.toml"
  - "packages/auto-palette-wasm/package.json"
  - "packages/auto-palette-wasm/tsdown.config.ts"
---
Flag a new dependency only for a concrete maintenance or security concern.

In `Cargo.toml`:

- Flag a `rust-version` change that does not update all three crates together.
- Flag added, removed, or renamed features, except `unstable-` ones.
- New feature names follow "Cargo Features" in CONTRIBUTING.md.

In the npm package:

- Check that every path in `exports`, `main`, `module`, and `types` is a file in the published package. A path under `dist` must match the exact name of a file that the build writes.
- Flag changes that leave a needed file out of the published package, or add sources, tests, or build settings to it.
