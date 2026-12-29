# Development Guide

## Prerequisites

- Install [rustup](https://rustup.rs/). The [toolchain file](../rust-toolchain.toml) selects Rust 1.101.0 with Cargo, rustfmt, and Clippy.
- For web builds: `wasm-pack` and `wasm-bindgen-cli`.
- For Python bindings: `maturin`.

For documentation changes, follow the [writing guide](WRITING_GUIDE.md).
The [glossary](GLOSSARY.md) defines shared project terms.

## Main Commands

The root workspace defines `default-members` for routine Rust work.
To include every crate, including bindings, use commands with `--workspace`.

| Command | Description |
|---------|-------------|
| `cargo build --workspace` | Build all crates |
| `cargo +1.85.0 check --workspace --all-targets --locked` | Check the minimum supported Rust version (MSRV) with the committed lockfile |
| `cargo test --workspace -q` | Run all unit and integration tests |
| `cargo fmt --all --check` | Check Rust formatting |
| `cargo clippy --workspace --all-targets -- -D warnings` | Check all targets; treat warnings as failures |
| `cargo test -p varnavinyas-parikshak --test corpus_snapshot -q` | Compare checker output with stored corpus snapshots |
| `cargo deny check advisories bans licenses sources` | Check dependencies, licenses, and security advisories |
| `bash web/build.sh` | Build `web/pkg` from WASM bindings |
| `bash web/package-artifact.sh` | Package the browser API for other applications |
| `bash web/smoke-test.sh` | Check web files and WASM assets |
| `node web/test-artifact.mjs` | Exercise the packaged browser API and origin presentation (Node 22+) |
| `bash crates/bindings-python/smoke-test.sh` | Exercise an installed Python wheel; select its environment with `PYTHON` |

### Cargo Aliases

These shortcuts are defined in `.cargo/config.toml`:

- `cargo t` -> Run tests
- `cargo c` -> Run clippy
- `cargo f` -> Run format

## Focused Test Commands

Use these commands to test the layer you changed:

- `cargo test -p varnavinyas-prakriya --tests -q`
- `cargo test -p varnavinyas-parikshak -q`
- `cargo test -p varnavinyas-parikshak --features grammar-pass -q`
- `cargo test -p varnavinyas-eval --tests -- --nocapture`
- `cargo test -p varnavinyas-eval --test grammar_eval -q`

## Development Sequence

```mermaid
flowchart TD
    A[Edit code or docs]
    B[Run focused tests]
    C[Run fmt + clippy]
    D[Run broader crate/workspace tests]
    E[Build web or browser artifact if relevant]
    F[Commit one scoped concern]

    A --> B --> C --> D --> E --> F
```

## Testing Strategy

Tests cover individual functions, interactions between crates, and linguistic behavior.

### 1. Unit Tests

Unit tests live in each crate's `src/` directory. They check individual functions and corner cases.

### 2. Integration Tests

Integration tests live in each crate's `tests/` directory.
They check interactions between modules, such as `parikshak` using `kosha`.

### 3. Gold Dataset Tests

`docs/tests/gold.toml` is the canonical correction dataset. All entries must pass.

Run the incorrect-form detection test:

```bash
cargo test -p varnavinyas-parikshak gold_incorrect_forms_detected -- --nocapture
```

### 4. Corpus Snapshot Tests

`crates/parikshak/tests/corpus_snapshot.rs` records full checker diagnostic
output for fixed corpora, including the grammar-pass variant.
When changing tokenization, pass ordering, arbitration, or broad fallback behavior, run:

```bash
cargo test -p varnavinyas-parikshak --test corpus_snapshot -q
```

If an intended behavior change requires new snapshots:

1. Refresh the snapshots with the command below.
2. Review the generated diff line by line.
3. Keep only changes that match the intended behavior.
4. Run the snapshot test again without the update variable.

```bash
VARNAVINYAS_UPDATE_CORPUS_SNAPSHOT=1 cargo test -p varnavinyas-parikshak --test corpus_snapshot -q
```

### 5. Property-Based Tests

We use `proptest` to verify invariants, such as:

- `transliterate(transliterate(x)) == x` (Round-trip)
- `normalize(normalize(x)) == normalize(x)` (Idempotence)

## Web And Browser Artifact Workflow

```text
Rust/WASM code
    ↓
bash web/build.sh
    ↓
web/pkg
    ↓
web/smoke-test.sh
    ↓
bash web/package-artifact.sh
```

- `web/js/rules-data.js` defines the rule-to-category mapping in the browser UI.
- Use stable `category_code` values as diagnostic keys.
- Use `web/package-artifact.sh` to package the API for browser and extension clients.
- Browser artifact releases are published from tags matching `browser-artifact-v*`.
- Download published browser artifacts from GitHub Releases.
- In restricted sandboxes, `web/smoke-test.sh` may skip HTTP-serving checks.
  A skip is expected if the static asset checks pass.

### Publishing Browser Artifacts

The website and browser API package have separate release workflows:

- A push to `main` triggers `.github/workflows/pages.yml`, which rebuilds and
  deploys the full web app.
- A `browser-artifact-v*` tag triggers
  `.github/workflows/release-browser-artifact.yml`, which rebuilds and uploads a
  versioned WASM ZIP to a draft GitHub release. The ZIP does not contain the web UI.

Before building a release candidate:

1. Commit the source changes.
2. Run the tests for the changed components.
3. Run `cargo deny check advisories bans licenses sources`.
4. Verify that client applications handle any new result values.

Build and inspect a local candidate with an explicit version:

```bash
ARTIFACT_VERSION=v0.1.5-rc.1 bash web/package-artifact.sh
bash web/smoke-test.sh
node web/test-artifact.mjs
unzip -l web/dist/varnavinyas-browser-artifact-v0.1.5-rc.1.zip
```

Compare `git_sha` in the packaged manifest and `build-info.json` with the intended Git commit.
The packager rebuilds by default. To reuse a verified build deliberately, set `REFRESH_WEB_WASM=0`.
Generated assets remain untracked.

After the candidate is accepted:

1. Confirm that the chosen version is unused.
2. Push the source commit.
3. Push its `browser-artifact-v<version>` tag.
4. Wait for the release workflow to pass.
5. Verify the uploaded ZIP and its manifest.
6. Publish the draft release.

Local packaging creates files only. The push to `main` deploys the website; the tag push creates the draft artifact release.
For changed package contents, use a new version. Keep published tags and release assets unchanged.

### Coordinated Artifact Releases

Python, CLI, iOS, and Android workflows also create draft releases.
To release a coordinated set:

1. Point all new release tags at the same source commit.
2. Push each tag separately.
3. Wait for all build and evaluation jobs to pass.
4. Confirm that `source_commit` matches across native package manifests.
5. If including a browser package, confirm that its `git_sha` matches the native `source_commit`.
6. Confirm that `fixtures.sha256` and `origin_fixtures.sha256` match across native package manifests.
7. Verify the uploaded package files against their manifest checksums.
8. Publish the verified draft releases together.

GitHub does not create tag-push events when more than three tags are pushed at once.
See the [GitHub push-event documentation](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#push).
Keep published tags unchanged.

## Continuous Integration (CI)

Builds, tests, formatting, lint checks, and releases use Rust 1.101.0.
The MSRV job checks all workspace crates and their targets with Rust 1.85.0.
To run this check locally, first install the older toolchain with `rustup toolchain install 1.85.0 --profile minimal`.
The `+1.85.0` override applies only to that Cargo command.

The GitHub Actions pipeline enforces:

1. build and test coverage on the Rust workspace
2. formatting and clippy
3. dependency/license/advisory checks
4. web and browser-artifact packaging checks where configured
5. installed Python wheel import and API checks on Python 3.10

When refreshing the advisory database, use a current `cargo-deny`.
Older versions may fail to parse newer CVSS formats before checking dependencies.
If parsing fails, update the tool and repeat the audit. A parser failure does not establish that dependencies passed.
