---
id: next-api
name: 1.0 API
paths:
  - "crates/auto-palette/src/next/**"
---
The 1.0 API in progress, behind `unstable-next`. Its changes need no CHANGELOG entry or semver note, but review its public API and design as strictly as a release.

- Public floats are `f64`.
- Public names describe behavior, not algorithms, except the variants of `Segmentation`.
- `#[must_use]` goes only on public functions that return a non-`Result` value.
- Output must be deterministic, with fixed tie-breaking and default seeds.
