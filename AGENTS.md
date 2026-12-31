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
- `just setup`, `just ready`, and `pnpm exec` (which `just format` and `just lint` use) can download packages.
- Follow [CONTRIBUTING.md](CONTRIBUTING.md#code-style) for code style and Cargo feature naming.
- Report which checks ran and what blocked any remaining checks.

## Commands

Run commands from the root. Run `just` to list recipes, see [CONTRIBUTING.md](CONTRIBUTING.md#pull-requests) for setup, and see [CI](.github/workflows/ci.yml) for checks by target.

| Task | Command |
| --- | --- |
| Format, then lint | `just format`, then `just lint` |
| Default Rust tests | `cargo nextest run --tests --all-features --workspace --exclude auto-palette-wasm` |
| Focused Rust tests | `just test-lib [filter]` or `just test-cli` |
| Check features and MSRV | `cargo check -p auto-palette --no-default-features` and `just msrv` |
| Library docs and [examples](crates/auto-palette/examples/README.md) | `just test-doc` and `just examples` |
| Markdown lint | `./node_modules/.bin/markdownlint-cli2 <file>` |
| Rust benchmarks | `just bench` |

## Testing

- Run default tests for Rust core or CLI changes. They enable `unstable-next` and cover the CLI's use of the library.
- DBSCAN neighbor order can change border assignments and palette rankings.
- CLI tests match exact hex strings, so a changed color or swatch count breaks them.
- Reproduce bugs through the affected public API, CLI, or Wasm wrapper. If no test catches one, add a regression test that fails before the fix.
- Use small, deterministic image fixtures. Explain why expected palette output changes.
- Reproduce slowdowns and benchmark before and after with the same input, algorithm settings, and environment.

## Wasm

| Task | Command |
| --- | --- |
| Rust Wasm tests | `just test-wasm` |
| Wrapper tests | `just build-wasm`, then `just test-wasm-js` (unit) or `just test-wasm-js-all` (unit and E2E) |
| Benchmarks | `just build-wasm`, then `just bench-wasm-js` |

- `just test-wasm` needs `wasm32-unknown-unknown`, `wasm-bindgen-test-runner`, and a browser WebDriver.
- `just build-wasm` uses the `wasm-pack` binary on `PATH`, which `just setup` installs. Browser E2E tests need Playwright Chromium.
- Rebuild Wasm before wrapper tests when Rust bindings change or a core change affects Wasm output.
- Vitest uses Wasm from `crates/auto-palette-wasm/dist/` and loads the wrapper from TypeScript source.
- After changing exports or bundling, check ESM `import` and CommonJS `require` on the built package.

## Contributions

- Follow [CONTRIBUTING.md](CONTRIBUTING.md#pull-requests) and the [PR template](.github/PULL_REQUEST_TEMPLATE.md), with `type/description` branch names (`just lint-branch`).
- Keep [Git hooks](.lefthook.yml) enabled.
- Leave changes behind `unstable-next` out of [CHANGELOG.md](CHANGELOG.md) until the 1.0 switch.
- See [CONTRIBUTING.md](CONTRIBUTING.md#releases) for releases.
