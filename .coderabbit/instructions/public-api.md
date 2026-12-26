---
id: public-api
name: Public API
---
Flag changes to the Rust public API, `@auto-palette/wasm` exports, or CLI flags and output that the PR description does not mention.

Unless the API is behind the `unstable-next` feature, also flag these changes when:

- The Unreleased section of `CHANGELOG.md` has no entry for them.
- They break existing users, and the PR description does not explain how to migrate.

When the expected colors or swatch counts in tests change, check that the PR explains why.
