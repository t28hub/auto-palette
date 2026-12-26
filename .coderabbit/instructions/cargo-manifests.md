---
id: cargo-manifests
name: Cargo manifests
paths:
  - "**/Cargo.toml"
---
- Flag a `rust-version` change that does not update all three crates together.
- Flag added, removed, or renamed features, except `unstable-` ones.
- New feature names follow "Cargo Features" in CONTRIBUTING.md.
- Flag a new dependency only for a concrete maintenance or security concern.
