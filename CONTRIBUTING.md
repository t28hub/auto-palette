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
   Install it from one of the [packages](https://github.com/casey/just#packages), e.g. `brew install just`, `cargo install just`, or `pnpm add -g rust-just`.

   ```sh
   just setup    # Install cargo tools (nextest, llvm-cov, wasm-pack, etc.) and Node.js dependencies
   ```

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

   CI runs these recipes too, with `format-check` in place of `format`, plus `msrv`, `test-doc`, `examples`, and `test-wasm-js-all`.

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

## Releases

1. Move the Unreleased entries in `CHANGELOG.md` to a dated section.
2. Sync the workspace and internal dependency versions in `Cargo.toml` with the dependency examples in `README.md` and `crates/auto-palette/README.md`.
3. Format, lint, run the default tests, and check the version with `just semver`, then push a `vX.Y.Z` tag to trigger [publishing](.github/workflows/release.yml).
4. Verify the publication on crates.io, create a GitHub release with the changelog highlights, and open a new Unreleased section.

## License

By contributing, you agree that your contributions are licensed under the repository [LICENSE](LICENSE).
