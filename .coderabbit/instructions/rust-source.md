---
id: rust-source
name: Rust source
paths:
  - "crates/*/src/**/*.rs"
---
- Outside tests, flag panics on valid input such as an empty, zero-sized, or fully transparent image.
- Check `width * height` overflow and casts between `u32`, `usize`, and `f64`.
- Keep one behavior per test; do not suggest `rstest` cases keyed on an expected `bool`.
