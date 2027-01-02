# Evaluate variables only when a recipe uses them
set lazy

# List available recipes when `just` is called without arguments
_default:
  @{{just_executable()}} --justfile {{justfile()}} --list -u

# Aliases
alias r := ready
alias f := format
alias l := lint
alias t := test

# Keep in sync with WASM_PACK_VERSION in .github/workflows/ci.yml
wasm_pack_version := "0.15.1"

# Keep in sync with ZIZMOR_VERSION in .github/workflows/ci.yml
zizmor_version := "1.33.1"

# Read from Cargo.lock, since wasm-bindgen-cli has to match wasm-bindgen
wasm_bindgen_version := replace_regex(`cargo pkgid --locked wasm-bindgen`, '.*@', '')

# Install all necessary tools and dependencies
[group('setup')]
setup: && setup-wasm-bindgen
  rustup toolchain install nightly --component rustfmt
  rustup target add wasm32-unknown-unknown
  cargo install cargo-binstall
  cargo binstall --no-confirm cargo-nextest cargo-llvm-cov cargo-deny cargo-udeps cargo-hack cargo-semver-checks cargo-mutants
  cargo binstall --no-confirm wasm-pack@{{wasm_pack_version}} zizmor@{{zizmor_version}}
  pnpm install

# Install the wasm-bindgen-cli version that matches Cargo.lock
[group('setup')]
setup-wasm-bindgen:
  cargo binstall --no-confirm wasm-bindgen-cli@{{wasm_bindgen_version}}


# Run all checks before commit
ready: format lint test check


# Format all files
[group('format')]
format: format-rust format-js format-toml format-markdown

# Format Rust files
[group('format')]
format-rust:
  cargo +nightly fmt --all

# Format JavaScript and TypeScript files
[group('format')]
format-js:
  pnpm exec biome format --write .

# Format TOML files
[group('format')]
format-toml:
  pnpm exec tombi format

# Fix Markdown files
[group('format')]
format-markdown:
  pnpm exec markdownlint-cli2 --fix "**/*.md"

# Check formatting of all files without writing
[group('format')]
format-check: format-check-rust format-check-js format-check-toml

# Check formatting of Rust files
[group('format')]
format-check-rust:
  cargo +nightly fmt --all -- --check

# Check formatting of JavaScript and TypeScript files
[group('format')]
format-check-js:
  pnpm exec biome format .

# Check formatting of TOML files
[group('format')]
format-check-toml:
  pnpm exec tombi format --check


# Lint all files
[group('lint')]
lint: lint-rust lint-doc lint-js lint-markdown lint-workflows

# Lint Rust files
[group('lint')]
lint-rust:
  cargo clippy --package auto-palette --all-targets --locked -- -D warnings
  cargo clippy --all-features --all-targets --locked -- -D warnings

# Lint Rust documentation
[group('lint')]
lint-doc:
  RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --package auto-palette
  RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features

# Lint JavaScript and TypeScript files
[group('lint')]
lint-js:
  pnpm exec biome lint .

# Lint Markdown files
[group('lint')]
lint-markdown:
  pnpm exec markdownlint-cli2 "**/*.md"

# Lint GitHub Actions workflows and the Dependabot configuration
[group('lint')]
lint-workflows:
  zizmor --offline --strict-collection .github

# The types of Conventional Branch in the order of its grammar, then the ones added here
branch_types := "feature|feat|bugfix|fix|hotfix|release|chore|ai|copilot|cursor|claude|codex|build|ci|docs|perf|refactor|test"
# Names that Dependabot and the Revert button of GitHub create
generated_branches := "dependabot/.+|revert-[0-9]+-.+"

# Lint a branch name, the current branch by default
[group('lint')]
lint-branch $name=`git branch --show-current`:
  #!/bin/sh
  # The name is empty on a detached HEAD, such as during a rebase.
  if ! printf '%s\n' "$name" | LC_ALL=C grep -qE '^({{generated_branches}}|({{branch_types}})/[a-z0-9]+([.-][a-z0-9]+)*)?$'; then
    echo "Invalid branch name: $name" >&2
    echo "Use type/description, such as feat/short-description. See CONTRIBUTING.md for the rules." >&2
    exit 1
  fi


# Run all checks
[group('check')]
check: lockfile lint deny advisories udeps

# Check that Cargo.lock is up to date with the Cargo.toml files
[group('check')]
lockfile:
  cargo update --workspace --locked

# Check licenses, sources, and duplicate versions of dependencies
[group('check')]
deny:
  cargo deny --locked check bans licenses sources

# Check for security advisories and unmaintained or yanked dependencies
[group('check')]
advisories:
  cargo deny --locked check advisories

# Check for unused dependencies
[group('check')]
udeps:
  cargo +nightly udeps --all-features --all-targets

# Lint the auto-palette library with every combination of its features
[group('check')]
features:
  cargo hack clippy --package auto-palette --feature-powerset --skip default --no-dev-deps -- -D warnings

# Check the workspace with the minimum supported Rust version
[group('check')]
msrv:
  cargo hack check --rust-version --workspace --all-features

# Check that the version of auto-palette fits its API changes since the last release
[group('check')]
semver:
  cargo semver-checks --package auto-palette


# Run all tests
[group('test')]
test: test-lib test-cli test-wasm

# Run auto-palette library tests
[group('test')]
test-lib *args:
  cargo nextest run --tests --all-features --package auto-palette {{args}}

# Run auto-palette library doc tests
[group('test')]
test-doc:
  cargo test --doc --all-features --package auto-palette

# Run auto-palette library examples
[group('test')]
examples:
  cargo run --example simple
  cargo run --example algorithm
  cargo run --example theme

# Run auto-palette-cli tests
[group('test')]
test-cli:
  cargo nextest run --tests --all-features --package auto-palette-cli

# Run auto-palette-wasm tests
[group('test')]
test-wasm:
  cargo test --tests --package auto-palette-wasm --target wasm32-unknown-unknown

# Run auto-palette-wasm JavaScript unit tests
[group('test')]
test-wasm-js:
  pnpm --filter @auto-palette/wasm test:unit

# Run all auto-palette-wasm JavaScript tests (unit and e2e) with coverage
[group('test')]
test-wasm-js-all:
  pnpm --filter @auto-palette/wasm test


# Run auto-palette library and CLI tests with coverage
[group('coverage')]
coverage *args='--html':
  cargo llvm-cov nextest --all-features --package auto-palette --package auto-palette-cli {{args}}


# The fixed seed gives property tests the same inputs every time, so the results change only with the code.
# Find mutants of the 1.0.0 API that no test catches
[group('mutants')]
mutants *args:
  PROPTEST_RNG_SEED=0 cargo mutants {{args}}

# Find mutants that no test catches in the changes since a base, including uncommitted ones
[group('mutants')]
mutants-diff base='origin/main': && (mutants "--in-diff" "target/mutants.diff")
  #!/bin/sh
  set -eu
  mkdir -p target
  # Add untracked files to a copy of the index, so the diff has them but they stay unstaged.
  cp "$(git rev-parse --git-path index)" target/mutants.index
  export GIT_INDEX_FILE=target/mutants.index
  git add --intent-to-add crates
  # Unlike git diff, this ignores the user's diff settings, which can hide every mutant.
  git diff-index -p --merge-base '{{base}}' > target/mutants.diff


# Run Rust benchmarks
[group('bench')]
bench:
  cargo bench --package auto-palette --features unstable-next

# Run WASM JavaScript benchmarks
[group('bench')]
bench-wasm-js:
  pnpm --filter @auto-palette/wasm test:bench


# Build all crates
[group('build')]
build: build-lib build-cli build-wasm

# Build auto-palette library
[group('build')]
build-lib:
  cargo build --package auto-palette --lib --release

# Build auto-palette-cli binary
[group('build')]
build-cli:
  cargo build --package auto-palette-cli --bins --release

# Build WASM package
[group('build')]
build-wasm:
  pnpm --filter @auto-palette/wasm build
