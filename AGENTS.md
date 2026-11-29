# AGENTS.md

auto-palette extracts colors from images via a Rust library, CLI, and Wasm package for browsers and Node.js.

## Project Structure

| Path | Responsibility |
| --- | --- |
| `crates/auto-palette/` | Core color and palette algorithms, with `src/next/` gated by `unstable-next`. |
| `crates/auto-palette-cli/` | CLI arguments and output formats, with integration tests in `tests/`. |
| `crates/auto-palette-wasm/` | Rust Wasm bindings. |
| `packages/auto-palette-wasm/` | `@auto-palette/wasm` TypeScript wrapper, bundling, and tests. |
| `gfx/` | Image fixtures for tests and examples. |

The CLI and Wasm use the stable `Palette` API.

## Development Guidelines

- Keep diffs focused and follow nearby code and test patterns.
- Keep experimental extraction changes in `crates/auto-palette/src/next/`.
- Do not read `.env`, `.env.*`, or `secrets/**`, including through recursive searches or scripts.
- Use network commands, including dependency installs and registry queries, only when requested.
- Follow [CONTRIBUTING.md](CONTRIBUTING.md#code-style) for code style and Cargo feature naming.
- Report which checks ran and what blocked any remaining checks.

## Commands

Run commands from the root. Use `just` to list recipes and see [CI](.github/workflows/ci.yml) for checks by target.

- See [CONTRIBUTING.md](CONTRIBUTING.md#pull-requests) for setup instructions.
- Check crate manifests for Rust requirements and `package.json` for Node.js and pnpm versions.

| Task | Command |
| --- | --- |
| Install tools and dependencies | `just setup` |
| Format, then lint | `just format`, then `just lint` |
| Default Rust tests | `cargo nextest run --tests --all-features --workspace --exclude auto-palette-wasm` |
| Focused Rust tests | `just test-lib` or `just test-cli` |
| Library test filter | `cargo nextest run --tests --all-features -p auto-palette -- test_name` |
| Rust Wasm tests | `just test-wasm` |
| Wasm wrapper tests | `just build-wasm`, then `just test-wasm-js` (unit) or `just test-wasm-js-all` (unit and E2E) |
| Rust tests across all three crates | `just test` |
| Local format, lint, tests, and dependency checks | `just ready` (includes `cargo audit`) |
| Build the Rust workspace | `cargo build --workspace` |
| Check features and MSRV | `cargo check -p auto-palette --no-default-features` and `just msrv` |
| Library docs and [examples](crates/auto-palette/examples/README.md) | `just test-doc` and `just examples` |
| CLI help | `cargo run -p auto-palette-cli -- --help` |
| Markdown lint | `pnpm exec markdownlint-cli2 <file>` |
| Extraction benchmarks | `just bench` for Rust. For Wasm, run `just build-wasm`, then `just bench-wasm-js`. |

- `just test-wasm` needs `wasm32-unknown-unknown`, `wasm-bindgen-test-runner`, and a browser WebDriver.
- `just build-wasm` uses `wasm-pack`. Browser E2E tests need Playwright Chromium.
- The release profile uses `opt-level = "z"` and LTO to reduce binary size. See [Cargo.toml](Cargo.toml).

## Testing

- Run default tests for Rust core or CLI changes. They enable `unstable-next` and cover the CLI's use of the library.
- DBSCAN neighbor order can change border assignments and palette rankings. Run CLI tests after neighbor search changes.
- Reproduce bugs through the affected public API, CLI, or Wasm wrapper. Verify fixes with the same input.
- If existing tests miss the bug, add a regression test that fails before the fix.
- Use small, deterministic image fixtures. Explain why expected palette output changes.
- Rebuild Wasm before wrapper tests when Rust bindings change or a core change affects Wasm output.
- Vitest uses Wasm from `crates/auto-palette-wasm/dist/` and loads the wrapper from TypeScript source.
- After changing exports or bundling, check ESM `import` and CommonJS `require` on the built package.
- Reproduce slowdowns and benchmark before and after with the same input, algorithm settings, and environment.
- Measure runtime in benchmarks. Verify palette results and swatch counts in correctness tests.

## Contributions

- Use `type/description` branch names and Conventional Commits. Keep [Git hooks](.lefthook.yml) enabled.
- Use the [PR template](.github/PULL_REQUEST_TEMPLATE.md), link related issues, and include screenshots when helpful.
- Update [CHANGELOG.md](CHANGELOG.md) for user-visible changes.

## Releases

- Move Unreleased entries to a dated changelog section.
- Sync the workspace and internal dependency versions in `Cargo.toml` with the dependency example in `README.md`.
- Format, lint, and run default tests before pushing `vX.Y.Z` to trigger [publishing](.github/workflows/release.yml).
- Verify publication on crates.io, create a GitHub release with changelog highlights, and open a new Unreleased section.
