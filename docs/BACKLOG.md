# Backlog

Last reviewed: 2026-09-29

This backlog is aligned against:

- `docs/Notices-pages-77-99.md`
- `docs/PS-Saisanik-Vyakaran-Varnavinyas-Page-327-349.md`
- `docs/RULE_SOURCE_POLICY.md`
- current implementation in `crates/prakriya`, `crates/parikshak`, `crates/lekhya`, `crates/sandhi`, `crates/samasa`, and `crates/vyakaran`

The source policy remains: prefer explicit Academy rules, prefer `PS-Saisanik...` when the two markdown sources conflict, and prefer rule-layer implementations over correction-table growth.

## Current State Notes

- The previous “Next 4-8 Weeks” window is expired.
- Current state now lives here instead of in a separate status page.
- `docs/tests/gold.toml` now has 122 fixture entries, not the older 91-entry shape.
- The old `अध्यन -> अध्ययन` implementation item is no longer open as an implementation bug: it exists in `docs/tests/gold.toml`, `crates/prakriya/src/correction_table.rs`, and the CLI flags it. The remaining work is source/audit cleanup because it is a stopgap, not a direct niyama derivation.
- `parikshak` now has a corpus snapshot regression gate and a documented arbitration contract in `crates/parikshak/ARBITRATION.md`.
- `kosha` now has lazy lexicon-tier overrides for attested forms that are unsafe as correction targets.
- Growing cited rule example lists have TSV inventory pilots under `data/rule_inventories/`.

## Current Implementation Snapshot

- Core utilities (`akshar`, `lipi`, `types`) are stable.
- `kosha` uses compile-time lexical assets; the current census reads 130,881 headword rows. Raw attestation is not a prescriptive correction verdict.
- `prakriya` is active and owns token-level orthography under `src/varna_vinyasa/`.
- `parikshak` is active and owns the production text checker, phrase/context passes, and stable diagnostic category codes.
- `lekhya` punctuation diagnostics are stable.
- `sandhi`, `vyakaran`, and `samasa` are active but still need broader eval coverage before being treated as mature language analysis layers.
- User-facing surfaces are active: CLI, web app, LSP, WASM, Python, C, and UniFFI bindings.
- No new user-facing diagnostic category codes were added by the arbitration, lexicon-tier, or ajanta-inventory work.

## Near-Term Priorities

Completed in the September source audit:

- Compact dotted abbreviations retain long-vowel initials and their dots,
  including fragments at EOF/newline; actual browser WASM tests cover both modes.
- Whole-word corrections precede speculative suffix detachment, with safe target
  validation and valid case/particle-stack regressions. Checker gold now requires
  all 97 expected word corrections and explanations.
- All 15 PS tatsam final-उ `(छ)` examples have a reviewed TSV inventory and
  accepted-form explanations; the existing वधू policy now has an exact rule.
- Sandhi and samasa gates require currently covered pairs/types individually.
  Named misses and the महोत्सव pair review remain visible.

The source-indexed scope/dependency ledger is in `RULES.md`. Its context-dependent
rows are dependencies for generalization, not blockers to reviewed inventory or
fixture work. Reviewed joined/dotted abbreviation vowel normalization is now
backed by `data/rule_inventories/ps_abbreviations.tsv`; broader spaced-chain
recognition remains open.

### 1. Section 3(क) Hrasva/Dirgha Closure

Focus on the rule gaps explicitly marked in `crates/prakriya/src/varna_vinyasa/hrasva_dirgha/*`.

- [x] Implement verb-sensitive hrasva rules over infinitive-backed verb paradigms (bare `-नू` imperatives stay preserved):
  - [x] `3(क)(अ)-8`: धातुहरू (infinitive-backed halanta roots)
  - [x] `3(क)(अ)-9`: क्रियापदहरू (infinitive, participial, and finite verb paradigms)
  - [x] `3(क)(आ)-7`: बिचका क्रियापद (`-उन्`, `-उँछ`, `-इस्` optative/active forms)
  - [x] `3(क)(आ)-8`: कर्म/भाव वाच्यका क्रियापद (`-इनु`/`-इने`/`-इन`/`-िन्छ`/`-इयो`)
  - [x] `3(क)(इ)-8`: `नु`/`छु` प्रत्यय भएका क्रियापद (`-नू` + auxiliary compounds and `-छू` finite forms; bare `-नू` imperatives preserved)
- [x] Close attached-vibhakti `3(क)(इ)-6` coverage (explicit `निम्ति`, attached `-देखी -> -देखि`, and bare homograph guards for `देखी`/`लागी`/`लाई`), leaving only bare context-free `लागी` out of scope.
  - [x] `3(क)(आ)-2`: suffix-family coverage (generalized to lexicon-backed tatsam/suffix-tagged headwords with valid-dirgha and case-inflection guards)
  - [x] `3(क)(इ)-6`: विभक्ति final hrasva coverage (`निम्ति` + attached `-देखी -> -देखि`, while protecting bare verb forms `देखी`/`लागी` and `लाई`)
- [x] Explicitly document final-dirgha semantic/context blockers in `crates/prakriya/src/varna_vinyasa/hrasva_dirgha/uu.rs` and `data/rule_inventories/final_ii_semantic_classes.tsv`:
  - `3(क)(ऊ)-4`: स्त्रीलिङ्गी विशेषण (reviewed examples implemented; semantic gender inference deferred)
  - `3(क)(ऊ)-6`: ईकारान्त निर्जीव नाम (reviewed examples implemented; animacy metadata deferred)
  - `3(क)(ऊ)-10`: विध्यर्थक र स्त्रीलिङ्गी क्रियापद (deferred where bare spellings depend on clause gender/imperative context)
- [x] Add targeted tests for verb-sensitive numbered subrules (`derive_tests.rs` & `source_rules.rs`), including nearest false-positive examples.

### 2. Section 3(घ) / PS-Saisanik Spacing Consolidation

`पदयोग/पदवियोग` is now the highest-risk expansion area because it is context-sensitive and the two source documents have known policy differences.

- [ ] Pause broad new phrase-family expansion until existing generalized passes have stronger eval coverage.
- [ ] Expand evaluated policy-sensitive families without reopening resolved policy implicitly:
  - `सरह`: resolved Notice-default join; broader inventory/ranking remains open
  - `थरी`: notice-backed classifier split with a legacy explicit rewrite for `सयथरी -> सय थरी`; generalized classifier handling remains deferred and `थरी` is not explicit in the current `PS-Saisanik` extract
  - broader `पदयोग-२` suffix inventory beyond current conservative `ज्यू` handling
  - broad `पदवियोग-१` baseline “each word separate” principle
- [x] Expand fixtures for implemented `PS-Saisanik` families (`crates/parikshak/tests/saishanik_spacing.rs`):
  - comparison splits: `जस्तो/जस्तै/जत्रो/जसरी` (plus inflected `जस्ता/जस्ती/जत्रा/जत्री`)
  - `... स्वरूप` joins
  - middle-name joins
  - one-meaning compound joins
  - institutional/title splits
  - `निपात`, `जना`, meaningful reduplication, nominal-verb, and multi-word samasa splits
- [x] Add false-positive fixtures for lexicon-attested joined forms that source policy still requires splitting (`crates/parikshak/tests/saishanik_spacing.rs`).

### 3. Correction Table Audit And Migration

Keep `crates/prakriya/src/correction_table.rs` from becoming a second rule engine.

- [ ] Migrate remaining Section 3-backed entries out of the correction table once rule-path parity tests exist.
- [ ] Keep true Section 4 shuddha/ashuddha entries in the table.
- [ ] Revisit current stopgaps:
  - `अध्यन -> अध्ययन`: source confirmation or replacement with a rule-backed path
  - `बिद्वान -> विद्वान्`: needs safe multi-step composition (`ब/व` plus halanta)
  - `भएकोमा -> भएकामा`: decide whether this belongs in lower `prakriya` derivation or only higher-level `तिर्यक्` handling
- [ ] Ensure every non-Section-4 table entry is documented in the `crates/prakriya/README.md` audit section with a removal/replacement path.

### 4. Other Rule Families

- [ ] Section 3(ख): broaden chandrabindu/shirbindu/panchham coverage, especially non-tatsam over-Sanskritized variants where pronunciation-based inference is currently conservative.
- [ ] Section 3(ग): harden exception handling for `श/ष/स`, `ब/व`, `य/ए`, `ऋ/रि`, `क्ष/छ्य`, and `ज्ञ/ग्या/ग्याँ` so rule fallbacks do not flag valid inflected or derivational forms.
- [ ] Section 3(ङ): continue halanta/ajanta context handling for ambiguous imperative-like forms and productive verb paradigms; PS loanword-ajanta example coverage is implemented through `data/rule_inventories/ajanta_halanta.tsv`, but broad origin-gated generalization remains deferred.
- [x] Section 5: keep punctuation stable, and expand positive/negative examples from the notice document for quote, slash, abbreviation, hyphen, ellipsis, and spacing behavior (`crates/lekhya/tests/section5_fixtures.rs`).
- [x] Section 3(च): document glyph/font/handwriting scope separately from automatic spelling correction; textual conjunct inspection belongs to `akshar`.

### 5. Evaluation And Fixture Coverage

- [ ] Resolve the remaining 8 entries in `docs/tests/needs_review.toml` into either `gold.toml`, explicit deferrals, or source-policy notes (12 verified entries promoted to `gold.toml`, including `दूध → दुध`, `बूढो → बुढो`, `एकता बद्ध → एकताबद्ध`, `सुसुचित → सुसूचित`, and `मुख्याई → मुख्याइँ`, and `एकाइ` retired as a confirmed source print defect).
- [x] Expand `docs/tests/grammar_sentences.toml`; now 24 sentence fixtures covering converbs, phrase style, samasa notes, and negative controls.
- [x] Decide whether to promote, keep suppressed, or remove disabled low-confidence grammar expectations:
  - `ergative-le-intransitive`: retired dead heuristic pending clause/syntax analysis (negative fixture and suppression test preserved)
  - `genitive-mismatch-plural`: retired dead heuristic pending clause/syntax analysis (negative fixture and suppression test preserved)
- [x] Expand reviewed compound evidence beyond the initial five interpretations;
  `docs/tests/samasa_gold.toml` now gates 18 reviewed winners across all six `SamasaType` classes and 20 negative cases.
- [x] Expand `docs/tests/morph_gold.toml` beyond the initial MVP morphology set (`docs/tests/morph_gold.toml` now has 44 nominal, verbal, and polarity fixtures).
- [x] Add source-alignment tests that sample each numbered Academy subsection, not only known correction examples (`crates/prakriya/tests/notices_alignment.rs` & `crates/parikshak/tests/notices_subsection_alignment.rs`).

## User-Facing And Release Work

- [ ] Keep web rule data aligned with Rust diagnostic categories whenever rule coverage changes.
- [ ] Re-check WASM bundle size after rule/data changes; optimize only if bundle growth becomes a real release blocker.
- [ ] Expand Python wheel platform coverage; Linux wheel releases and import/API smoke checks already run on `python-artifact-v*` tags. Package-index publishing is separate.
- [x] Expose additive origin-provenance APIs through Python/UniFFI and CLI while preserving the four-way compatibility enum. iOS/Android generated bindings share the UniFFI API.
- [x] Add an additive origin-provenance API (`varnavinyas_classify_with_provenance`) to the C binding while keeping `varnavinyas_classify` backward-compatible.
- [ ] Keep the browser artifact versioning workflow aligned with downstream consumers.

## Done / Superseded From Previous Backlog

- [x] README onboarding refresh: completed in `docs: simplify README onboarding`.
- [x] `अध्यन -> अध्ययन` implementation path: present as a correction-table stopgap with gold coverage.
- [x] Browser extension ownership moved downstream; this repo now tracks browser artifact packaging and contract work instead.
