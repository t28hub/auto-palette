# Contributing to `auto-palette`

This project welcomes contributions from the community. Please read this guide before opening issues or pull requests.  
Note: This project is released with a [CODE_OF_CONDUCT](CODE_OF_CONDUCT.md). By participating, you agree to abide by it.

## Issues

Use [GitHub Issues](https://github.com/t28hub/auto-palette/issues) for bugs, enhancements, and questions.  
Please search existing issues before filing a new one.

## Pull Requests

Please follow these steps:

1. Fork and clone the repository

   ```sh
   git clone git@github.com:t28hub/auto-palette.git
   cd auto-palette
   ```

2. Install dependencies

   This project uses [just](https://just.systems/) as a task runner. Run `just` to see all available commands.
   Install version 1.48 or later from one of the [packages](https://github.com/casey/just#packages), e.g. `brew install just`, `cargo install just`, or `pnpm add -g rust-just`.

   ```sh
   rustup update stable    # Cargo tools may need a recent Rust
   just setup              # Install cargo tools (nextest, llvm-cov, wasm-pack, etc.) and Node.js dependencies
   ```

   `just setup` also updates your `nightly` toolchain, and can upgrade or downgrade the tools in `~/.cargo/bin`.
   When the `wasm-bindgen` version in `Cargo.lock` changes, run `just setup-wasm-bindgen` to install the matching `wasm-bindgen-cli`.

3. Create a feature branch

   ```sh
   git checkout -b feat/short-description
   ```

   Name it `type/description`, as in [Conventional Branch](https://conventionalbranch.org/). A Git hook checks the name on push, and CI checks it except on pull requests from forks.

   - In addition to the types of Conventional Branch, use `build`, `ci`, `docs`, `perf`, `refactor`, or `test`.
   - Write the description in lowercase letters and numbers, separated by single hyphens or dots (e.g., `release/v1.2.0`).
   - Choose the name before opening a pull request, since renaming its branch closes it.
   - Names that Dependabot and the Revert button of GitHub create are accepted as they are.

4. Make changes and write tests

5. Format, lint, and test

   ```sh
   just ready    # Run formatting, linting, tests, and checks
   ```

   Or run each step individually:

   ```sh
   just format   # Format all files
   just lint     # Lint all files
   just test     # Run all tests (lib, cli, wasm)
   just check    # Run lint, deny, advisories, and udeps
   ```

   CI runs these recipes too, with `format-check` in place of `format`, plus `features`, `msrv`, `test-doc`, `examples`, and `test-wasm-js-all`.

6. Ensure no regressions and update docs/CHANGELOG if user-visible

7. Open a pull request

   - Use clear descriptions, link issues (e.g., "Closes #123").
   - Follow Conventional Commits (e.g., `feat(wasm): add browser e2e`).

8. If the pull request changes code, check that CodeRabbit reviewed it before merging

   CodeRabbit reviews a pull request once, and its check passes even when it says "Review rate limited".
   If the review was rate limited, or later commits need another one, comment `@coderabbitai review` and wait for "Review completed".
   When rate limited, first wait as long as CodeRabbit's comment says.

## Code Style

- Rust: [rustfmt](https://github.com/rust-lang/rustfmt) with repo config (`.rustfmt.toml`) and clippy.
- TOML: [Tombi](https://github.com/tombi-toml/tombi) (`.tombi.toml`).
- JavaScript/TypeScript/JSON: [Biome](https://biomejs.dev/) (`biome.json`).
- Markdown: [markdownlint](https://github.com/DavidAnson/markdownlint-cli2) (`.markdownlint-cli2.yaml`).
- GitHub Actions: [zizmor](https://github.com/zizmorcore/zizmor).

### Cargo Features

- Use lowercase kebab-case, except that a feature named after a dependency keeps the crate's name.
- Name a feature after what it enables, without `use-`, `with-`, or `no-` prefixes.
- Prefix features that are not covered by semver with `unstable-`.
- If the public API takes or returns a dependency's types, add the dependency's version to the feature name: `<crate>-<major>_<minor>` for 0.x (e.g. `image-0_25`) and `<crate>-<major>` for 1.0 and later. For a new version, add a feature such as `image-0_26` backed by a renamed dependency.
- Name the feature for serde support `serde`, without a version, as the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/interoperability.html#c-serde) recommend.

## Property Tests

Property tests use [proptest](https://proptest-rs.github.io/proptest/) to check a condition on random inputs. They run with the other tests.

- Add one when a condition holds for every input, such as a round trip or a range of values.
- Set `PROPTEST_CASES` to try more inputs than the default 256, e.g. `PROPTEST_CASES=10000 just test-lib`. The weekly CI run also tries more inputs, and new ones each time.
- When a test fails, proptest saves the seed of the input under `proptest-regressions` and tries it first in later runs. To reproduce a failure in CI, add the `cc` line in the log to the file that the log names.
- Commit the saved file with the fix, and add an ordinary test with the failing input. After a change to how inputs are generated, a seed can produce a different input.

## Mutation Tests

[cargo-mutants](https://mutants.rs/) breaks the code in one place at a time and lists the changes, called mutants, that no test catches. It covers `crates/auto-palette/src/next/`.

- Run `just mutants-diff` to check your changes since `origin/main`. All of `next` takes hours with `just mutants`, so a [weekly workflow](.github/workflows/mutants.yml) runs it and lists the missed mutants in its summary.
- For a missed mutant, add a test that checks the result it changes. If no test can catch it, exclude it in `.cargo/mutants.toml` with the reason.

## Releases

1. Move the Unreleased entries in `CHANGELOG.md` to a dated section.
2. Sync the workspace and internal dependency versions in `Cargo.toml` with the dependency examples in `README.md` and `crates/auto-palette/README.md`.
3. Format, lint, run the default tests, and check the version with `just semver`, then push a `vX.Y.Z` tag to trigger [publishing](.github/workflows/release.yml).
4. Verify the publication on crates.io, create a GitHub release with the changelog highlights, and open a new Unreleased section.

## License

By contributing, you agree that your contributions are licensed under the repository [LICENSE](LICENSE).
