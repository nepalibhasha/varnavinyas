# Repository Guidelines

## Project Structure & Module Organization
This is an active Rust workspace for Nepali orthography tooling.

- `crates/akshar`, `crates/lipi`, `crates/shabda`, `crates/types`, `crates/sandhi`, `crates/prakriya`: core language/data/model crates.
- `crates/kosha`: lexicon (FST-backed lookup + headword metadata).
- `crates/lekhya`: punctuation checker (Section 5 rules).
- `crates/parikshak`: end-to-end checker pipeline (word + punctuation diagnostics), optional grammar/samasa passes.
- `crates/vyakaran`, `crates/samasa`: grammar/samasa libraries (used by eval/parikshak feature paths).
- `crates/eval`: rule/eval harness over curated fixture sets.
- `crates/cli`, `crates/lsp`: CLI and language-server surfaces.
- `editors/vscode/`: VS Code extension (LSP client, Devanagari word configuration, and tests).
- `crates/bindings-python`, `crates/bindings-wasm`, `crates/bindings-uniffi`, `crates/bindings-c`: public bindings.
- `web/`: browser UI (editor/checker + word inspector + rules reference) backed by WASM bridge modules in `web/js/*`.
- `docs/RULE_SOURCE_POLICY.md`, `docs/Notices-pages-77-99.md`, `docs/PS-Saisanik-Vyakaran-Varnavinyas-Page-327-349.md`: normative policy and linguistic rule sources.
- `docs/tests/gold.toml`: canonical correction dataset used by tests.
- `docs/tests/grammar_sentences.toml`, `docs/tests/morph_gold.toml`, `docs/tests/samasa_gold.toml`: eval fixtures for grammar/morph/samasa.
- `docs/tests/mobile_diagnostics.json`, `docs/tests/origin_classification.json`: cross-surface binding fixtures.
- `data/words.txt`, `data/headwords.tsv`: compile-time assets for `kosha` (built into a zero-copy borrowed FST in `build.rs` and embedded metadata).
- `data/lexicon_overrides.tsv`, `data/headword_display_overrides.tsv`: reviewed lexicon-quality overrides (used by `kosha().is_correction_target(word)`) and display headword repairs.
- `data/rule_inventories/*.tsv`: schema-checked rule inventories compiled into rule modules; rows must carry source and review status.
- `reference/vidyut/`: read-only architecture reference.
- Community/process files live under `.github/`: `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`, `SUPPORT.md`, pull-request template, issue templates, and CI workflows.

## Build, Test, and Development Commands
- `cargo build --workspace` — build all workspace crates.
- `cargo +1.85.0 check --workspace --all-targets --locked` — check minimum Rust version compatibility.
- `cargo test --workspace -q` — run all tests (default feature sets).
- `cargo clippy --workspace --all-targets -- -D warnings` — strict lint gate.
- `cargo fmt --all --check` — formatting check.
- `cargo test -p varnavinyas-parikshak gold_incorrect_forms_detected -- --nocapture` — inspect gold detection rate.
- `cargo test -p varnavinyas-eval --test sandhi_eval -- --nocapture` — inspect sandhi split coverage/false-positive rate.
- `cargo test -p varnavinyas-eval --tests -- --nocapture` — run standard eval suite (excludes `#[ignore]` census tests).
- `cargo test -p varnavinyas-eval --test checker_invariants -- --nocapture` — run sampled invariant and gold bare/inflected idempotency checks.
- `cargo test -p varnavinyas-eval --release --test checker_invariants full_lexicon_invariant_census -- --ignored --nocapture` — run the full-lexicon invariant census (~209K words + ~131K headwords).
- `cargo test -p varnavinyas-shabda --features iterative-decompose -q` — test `shabda` with `iterative-decompose` (enabled by `eval`, WASM, and Python).
- `cargo test -p varnavinyas-parikshak --features grammar-pass -q` — run grammar-pass integration checks.
- `cargo test -p varnavinyas-parikshak --test corpus_snapshot -q` — compare checker output against the fixed corpus snapshots.
- `VARNAVINYAS_UPDATE_CORPUS_SNAPSHOT=1 cargo test -p varnavinyas-parikshak --test corpus_snapshot -q` — intentionally refresh corpus snapshots after reviewing the diff.
- `cargo test -p varnavinyas-eval --test grammar_eval -q` — grammar eval regression pass.
- `cargo bench --workspace --no-run` — verify workspace benchmarks compile (mirrors CI; run `cargo bench -p varnavinyas-parikshak --bench checker` to benchmark checker throughput).
- `cargo deny check advisories bans licenses sources` — dependency/license/advisory gate (mirrors CI deny job).
- `bash web/build.sh` — build `web/pkg` (enforces lockfile-matched `wasm-bindgen-cli` version).
- `bash web/package-artifact.sh` — package the downstream browser WASM artifact ZIP into `web/dist/` (refreshes `web/pkg` by default; set `REFRESH_WEB_WASM=0` to reuse prebuilt artifacts).
- `node web/test-artifact.mjs` — exercise the packaged browser API and origin presentation checks.
- `node --test web/tests/*.test.mjs` — run web JS unit tests.
- `web/smoke-test.sh` — static serving and asset/module availability checks for web app + WASM bundle.
- `cd editors/vscode && npm ci && npm run compile && npm test` — build and test the VS Code extension (mirrors CI).

Use `rg` for search, e.g. `rg "check_word" crates/parikshak`.

## Coding Style & Naming Conventions
- Use Rust 1.101.0 for development and CI on Edition 2024. Keep APIs explicit, deterministic, and compatible with Rust 1.85.0 (MSRV).
- Naming: `snake_case` (functions/modules), `PascalCase` (types/enums), `SCREAMING_SNAKE_CASE` (constants).
- Prefer small, composable modules with clear crate boundaries.
- Keep rule citations and explanations traceable to Academy sections in diagnostics.
- Prefer precision over speculative analysis in morphology/sandhi UX: avoid showing decompositions unless components are lexically plausible.
- In Section 3 rule modules, keep implementations auditable against `docs/Notices-pages-77-99.md`:
  - order code/comments by Academy subsection and numbered subrule where practical
  - keep broad fallbacks below specific numbered rules
  - when a subrule is not implemented yet, leave an explicit `TODO` note instead of silently skipping it
- Avoid over-abstracting the rule engine. Prefer plain rule functions plus lightweight shared helpers over trait-heavy frameworks or mini-DSLs.
- When adding fallback rules, make them conservative:
  - specific numbered rules should beat generic fallbacks
  - if a fallback produces the same correction as a more specific rule, suppress the fallback rather than surfacing redundant alternates
- When adding or growing inventories, prefer `data/rule_inventories/*.tsv` with mandatory `source` and `review_status` fields plus parser tests over hand-maintained Rust lists once the inventory is growing or policy-sensitive.
- Lexicon membership is not automatically a safe correction target. Use `kosha().is_correction_target(word)` for suggested outputs when false positives can arise from merely attested forms.
- Follow `docs/RULE_SOURCE_POLICY.md` (`docs/PS-Saisanik-Vyakaran-Varnavinyas-Page-327-349.md` overrides `docs/Notices-pages-77-99.md` when they conflict). Keep non-Academy typographic or stylistic preferences out of default `Error` corrections and `check_word()`.
- Use `varnavinyas_kosha::part_of_speech` predicates (`is_noun`, `is_adjective`, `is_pronoun`, etc.) instead of raw `entry.pos.starts_with(...)` string checks.
- Use `varnavinyas_akshar::orthographic_lookup_form()` when comparing Devanagari words that may contain `ZWNJ`/`ZWJ`, preserving the writer's joiners in source spans and corrections. When a correction comes from the lookup form, pass it through `restore_shaping_controls()`.
- Keep `kosha` initialization lean and zero-copy for WASM/browser and mobile targets; weigh cold-start heap memory before adding eager indexes.
- For `parikshak` overlap behavior, keep `crates/parikshak/ARBITRATION.md` aligned with code. Current precedence is `kind > specificity > pass > confidence`; broader padayog rewrites suppress nested diagnostics only when their replacement already includes the nested correction.

## Documentation Writing

- For new or revised English technical documentation, follow [docs/WRITING_GUIDE.md](docs/WRITING_GUIDE.md) and use [docs/GLOSSARY.md](docs/GLOSSARY.md).
- Apply the guide as documents change. Its STE-inspired sentence-length targets are advisory; do not claim full ASD-STE100 compliance.
- Preserve technical meaning, uncertainty, API names, commands, paths, examples, and citations. Keep normative Nepali transcripts and quoted source wording unchanged.
- Preserve historical release notes unless they need a factual correction. Review Nepali UI prose separately for clarity.

## Testing Guidelines
- Treat `docs/tests/gold.toml` as authoritative ground truth.
- Add regression tests for every bug fix (false positive and false negative paths).
- Keep tests near behavior:
  - crate unit tests in `src/*`
  - integration tests in `crates/*/tests/*`
- For grammar-pass issues, follow `docs/tests/ERROR_TRIAGE.md` and update fixtures in `docs/tests/grammar_sentences.toml`.
- Ensure changes pass `cargo test --workspace`, strict `clippy`, and `cargo fmt --check` before review (plain `cargo test` covers only the 14 default workspace members, excluding bindings).
- When editing `crates/shabda` morphology, run `clippy` and tests with `--features iterative-decompose` as well as default features.
- When changing word or inflection checking, run `cargo test -p varnavinyas-eval --test checker_invariants -- --nocapture` to catch correction cycles and lost inflected corrections.
- When changing rule selection or fallback behavior in `prakriya`, add targeted tests for:
  - winner stability (`derive()` still picks the intended top hit)
  - duplicate-hit suppression where applicable
  - any intended multi-hit case that should remain visible to callers
- When changing text-level pass ordering, tokenization, arbitration, or broad checker fallbacks, run corpus snapshot tests. Any snapshot update must be reviewed line-by-line and should contain only intended diagnostic changes.
- When changing diagnostic payload shape, update all affected surfaces together:
  - `crates/parikshak`
  - CLI JSON/text
  - WASM bindings
  - Python/UniFFI/C bindings as needed
  - binding crate READMEs and generated/exported headers where applicable
  - web UI renderers and smoke coverage
  - LSP/VS Code configuration if category codes or runtime checker options change

## Web Maintenance Notes
- `web/js/rules-data.js` is the source of truth for the Rules Reference tab and rule tooltip mapping used by checker/inspector.
- When updating grammar/punctuation behavior from Academy notices, keep `web/js/rules-data.js` aligned with `docs/Notices-pages-77-99.md` (especially Section 4 and Section 5 examples/terminology).
- Keep `categoryCode` values stable in web data (`ShuddhaTable`, `HrasvaDirgha`, `Chandrabindu`, `ShaShaS`, `BaVa`, `RiKri`, `Halanta`, `AadhiVriddhi`, `YaE`, `KshaChhya`, `GyaGyan`, `Sandhi`, `Punctuation`) to avoid breaking diagnostic highlighting and filter chips.
- Keep diagnostics keyed by `category_code` (stable Rust enum code), not display labels.
- Keep LSP and VS Code category toggles aligned with stable diagnostic category codes. If categories are intentionally grouped, document the grouping explicitly; otherwise expose each stable category independently.
- `prakriya::collect_rule_hits()` is the additive API for alternate applicable reasons; `derive()` still returns only the winning correction path.
- `parikshak` arbitration and corpus snapshots are backend-only unless they alter emitted category codes, rule codes, spans, or payload shape. If only rule-reference wording changes, update `web/js/rules-data.js` and run `web/smoke-test.sh`; bindings/LSP normally do not need code changes.
- If a correction needs two independent rule passes to reach the final form, do not silently drop its correction-table entry until the rule engine can compose those steps. Document that holdout in the correction-table audit section of `crates/prakriya/README.md`.
- If `WordAnalysis` or `Diagnostic` gains new fields, keep the web checker and inspector aligned so new backend data is either rendered intentionally or ignored intentionally.
- Run `web/smoke-test.sh` for web changes. In sandbox-restricted environments, HTTP serving checks may be intentionally skipped; treat this as expected if all non-network checks pass.
- Browser artifact packaging depends on generated WASM in `web/pkg`. Use `bash web/package-artifact.sh` (which refreshes `web/pkg` by default) to avoid stale crate-to-artifact drift. Set `REFRESH_WEB_WASM=0` only when intentionally reusing prebuilt artifacts.

## Commit & Pull Request Guidelines
- Use Conventional Commits: `feat:`, `fix:`, `docs:`, `test:`, `refactor:`, `chore:`.
- Keep each commit scoped to one concern.
- Credit human contributors and preserve their `Co-authored-by` trailers. Never add a coding agent as an author, committer, or co-author.
- Omit automatic tool signatures, promotional links, and "Generated by" footers from commits and PR descriptions. Keep relevant disclosures about tool use in the description.
- Before opening or merging a PR, check every incoming commit with `.githooks/commit-msg --history HEAD` on the PR branch. Ask contributors to remove any agent attribution before merging.
- PRs should include:
  - problem statement
  - key design decisions/tradeoffs
  - impacted crates/files
  - test/lint evidence (commands + outcomes)
