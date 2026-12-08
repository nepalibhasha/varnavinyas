# Integration Notes

## Current release set

Browser v0.1.9 and Python/CLI/iOS/Android v0.1.6 share one source commit.
The [release notes](releases/native-v0.1.6.md) describe expanded `3(क)` verb
and abbreviation rules, inflection cycle fixes, and strict/editorial handling.
Existing checker calls, diagnostic fields, stable category codes, and defaults remain available.

For reviewed spelling variants:

1. Display `Variant` diagnostics as optional forms.
2. Count them separately from errors.
3. Exclude them from bulk correction.

When upgrading mobile packages, install generated bindings with their matching native libraries.

## Word Analysis and Explanations

To present origin and explanatory notes in a browser client, use `analyze_word_value`.
Its JSON-string equivalent is `analyze_word`.

| `origin_source` | Meaning | Presentation |
| --- | --- | --- |
| `kosha`, `override` | Dictionary metadata or reviewed evidence | Documented origin |
| `heuristic` | Inference from spelling patterns | Label as inferred |
| `unknown` | No origin evidence; `origin_confidence` is zero | Show unknown origin |

For unknown evidence, word analysis also returns `origin: "unknown"`.
These are additional string values in existing fields.
Handle them as unknown origin. Do not substitute a देशज label.
Lexicon membership alone does not establish origin.

Browser artifact manifests advertise origin support through:

- `capabilities.word_analysis_origin_provenance`
- `capabilities.word_analysis_origin_sources`

If an origin or source value is unrecognized, present it as unknown.

Rust `classify()` and the Python, C, and UniFFI `classify` wrappers retain a best-effort four-way category for compatibility.
`decompose_word_value().origin` and existing Python decomposition origin fields
have the same limitation. Their fallback `Deshaj` is not documented etymology.

Starting with native v0.1.2, Python `shabda.classify_with_provenance()` and Swift/Kotlin `classifyWithProvenance` expose an `OriginDecision`:

| Field | Meaning |
| --- | --- |
| `origin` | Optional origin category; absent when evidence is unknown |
| `source` | `Override`, `Kosha`, `Heuristic`, or `Unknown` |
| `confidence` | Evidence score; zero when evidence is unknown |

Only `origin` is nullable. Unknown origin is `None` in Python, `nil` in Swift, and `null` in Kotlin.
This API adds provenance without changing the existing `Origin` enum.

For Rust provenance results, use `classify_with_provenance()` and its `supported_origin()` method to omit the legacy fallback.
Evidence scores are not calibrated probabilities. The C wrapper still lacks a provenance function.

CLI `classify WORD --format json` returns these three fields with lowercase category and source codes.
It uses JSON `null` for unknown origin. The existing `check` command is unchanged.
Python, UniFFI, and CLI provenance results use a nullable origin.
Browser word analysis uses the string `"unknown"`.

### Limits of Word Analysis

An omitted morphological split means there is insufficient evidence for a supported analysis.
The word can still have a derivation. For example:

- `संघीय` no longer supplies `सम् + घीय` through circular sibling evidence.
- `हामी` does not use the unrelated noun `हाम` to justify an ई suffix.

The explicitly documented `तिनी = तिन + ई` analysis remains available.

`derive()` preserves ambiguous root/imperative pairs such as `हेर` / `हेर्`.
Word analysis explains both source rules without proposing a context-free
replacement. An unchanged derivation is not a claim that every grammatical
use of that spelling is correct.

Use `rule_code` for reference links.
Use `alternate_reasons` or alternate rule notes for independently supported additional explanations.
Their count can decrease when unsupported or redundant reasons are removed.

In the web editor, the current text diagnostic determines the correction and severity.
Isolated word analysis adds compatible linguistic information.

## Orthography Mode

The checker supports two orthography policies:

- `academy-strict`: compatibility default. Reviewed common forms such as `संघीय`
  produce `kind: "Error"`, with the Academy spelling in `correction`.
- `common-editorial`: those reviewed common forms produce `kind: "Variant"`.
  The Academy spelling remains in `correction`.

The JSON diagnostic shape is unchanged. Use the existing `kind` field to determine client behavior:

- Treat `Error` as blocking.
- Treat `Variant` as non-blocking unless the user explicitly wants suggestions
  to fail a check.
- For `Ambiguous`, display the conditional reading and its explanation.
  Require individual review. Exclude it from bulk correction.
  A nonempty `correction` does not establish an error.

### Conditional Converb Readings

Starting with browser v0.1.6 and native v0.1.3, selected converb contexts can emit `Ambiguous` with grammar heuristics disabled.
A converb connects an action to another verb. For example,
`पत्रहरूलाई लेखि पठाइन्` offers `लेखी` if the intended meaning is “having
written”; the independent short noun/adverb reading remains valid. These
suggestions behave the same in both orthography modes.

Isolated word checks preserve known short forms.
Possession, punctuation, quotes, and line boundaries do not establish the required context.
These suggestions use limited grammatical evidence. They do not resolve general sentence ambiguity.

### Reviewed Variants

The common-editorial boundary is curated, not frequency-based. Adding a future
variant requires:

1. Evidence for the prescribed strict form from the Academy references or lexicon.
2. Evidence that the common form is stable enough for editorial use.
3. A source note in `crates/parikshak/src/checker/orthography_variants.rs`.
4. Tests proving strict mode remains blocking and common-editorial mode emits a
   variant.

Current reviewed common-editorial variants:

| Common form | Strict form | Category |
| --- | --- | --- |
| `संघीय` | `सङ्घीय` | `Chandrabindu` |
| `संघ` | `सङ्घ` | `Chandrabindu` |
| `संचार` | `सञ्चार` | `Chandrabindu` |
| `संकेत` | `सङ्केत` | `Chandrabindu` |
| `संसद` | `संसद्` | `Halanta` |
| `कांग्रेस` | `काङ्ग्रेस` | `Chandrabindu` |

### Option Names by Interface

| Interface | Option |
| --- | --- |
| CLI | `--orthography-mode academy-strict\|common-editorial` |
| Rust | `CheckOptions { orthography_mode, ... }` |
| LSP | `orthographyMode` or legacy `orthography_mode` |
| WASM | `check_text_value_with_options(text, grammar, orthography_mode)` |
| Python | `orthography_mode="academy_strict"` or `"common_editorial"` |
| C | `varnavinyas_check_text_with_all_options(..., orthography_mode, ...)` |
| UniFFI | `check_text_with_all_options(..., OrthographyMode, ...)` |

For browser artifacts, `check_text_value(text, grammar)` remains the compatible default API.
It uses `academy-strict`.
If `manifest.json` advertises explicit policy selection, use `check_text_value_with_options(text, grammar, orthography_mode)` to select a mode.

## Upgrade Checklist

1. Select browser, Python, CLI, and mobile artifacts from one source commit.
2. Confirm that native manifests' `source_commit` matches the browser manifest's `git_sha`.
3. Confirm that `fixtures.sha256` and `origin_fixtures.sha256` match across native package manifests.
4. Install generated Swift/Kotlin bindings with their matching native libraries.
5. Preserve the user's orthography-mode selection.
6. Rebuild client application assets.
7. Regenerate any precomputed sample diagnostics.
8. Test UTF-8 span conversion with emoji and repeated words.

API signatures, the diagnostic schema, and the default orthography policy are unchanged in this release set.

## Progressive verb constructions

The checker accepts regular progressive participles supported by dictionary verb lemmas before guessing case suffixes.
`खोजिरहेको`, `खोजिरहेकी`, and `खोजिरहेका` must not become `खोजिरहनेको/की/का`.
This behavior applies with grammar on or off, in both orthography modes, and through every checker binding.
Outer inflections such as `खोजिरहेकाले` retain the progressive base and a separate `ले`.
Rule-backed spelling corrections still take precedence.

The additive `shabda::analyze_progressive()` API returns a supported reading or
`None`, with `surface`, `main_form`, `main_lemma`, `auxiliary_form`,
`auxiliary_lemma`, and `negative`.
For `खोजिरहेको`, the surface parts are `खोजि + रहेको`.
Their dictionary lemmas are `खोज्नु` and `रहनु`.
`खोजि` is a linking form; it is not a dictionary lemma.
Here, `को` is internal to the participle; it is not a genitive case marker.
The inspector presents this as verb construction information.

Python exposes `shabda.analyze_progressive()` returning a read-only
`ProgressiveAnalysis` or `None`. Generated Swift/Kotlin bindings expose
`analyzeProgressive()` with an optional record. WASM offers JSON
`analyze_progressive()` and typed `analyze_progressive_value()`.
The browser manifest advertises `progressive_verb_analysis`.

C `varnavinyas_analyze_progressive()` returns:

- Owned JSON for supported forms. Free it with `varnavinyas_free_string`.
- JSON `null` for unsupported forms.
- A null pointer for invalid input.

Existing signatures and diagnostic fields are unchanged.

The analysis checks the short linking vowel `ि/इ` and independently attested verb infinitives.
It supports an optional negative `न`.
Reviewed irregular linking forms `गइ -> जानु` and `भइ -> हुनु` are stored in `data/rule_inventories/verb_linking_forms.tsv`.
The inventory includes source evidence and parser checks.
The analysis does not infer sentence agreement, tense, other irregular stems, or arbitrary auxiliary chains.

For a suffixed word, first obtain the stem from the outer affix API.
Then request progressive analysis of that stem.
An absent analysis does not establish a spelling error.

To deliver these changes to clients, rebuild browser and native artifacts.
Install generated Swift/Kotlin code with its matching native library.

## Relational suffix roles and joining

The affix analysis distinguishes reviewed postpositions (`सम्म`, `सँग`, `सँगै`,
`तिर`, `भित्र`) from case markers such as `को` and `ले`. Comparison use of `सरह`
has its own role:

- `मानिससरह` has host `मानिस` and comparison marker `सरह`.
- `घरसम्म` has host `घर` and postposition `सम्म`.

These analyses identify parts of the input spelling. They do not establish that every joined word is a compound.
The reviewed inventory is `data/rule_inventories/relational_suffixes.tsv`.

Rust and Python append `AffixKind::Postposition` and `AffixKind::ComparisonMarker`
without changing existing members. WASM affix segments can now carry
`kind: "postposition"` or `kind: "comparison_marker"`.
Previously, reviewed postpositions were reported as `case_marker`.
If your client exhaustively matches affix roles, handle both new values.
UniFFI and C do not expose this affix enum. Their checker diagnostic schema remains unchanged.
The browser manifest lists the supported roles in `capabilities.affix_segment_kinds`.

The checker generalizes `मानिस सरह -> मानिससरह` using noun headword evidence.
It generalizes `घर सम्म -> घरसम्म` using authoritative host evidence.
It avoids joining case-bearing hosts such as `मानिसको सरह` and `घरको सम्म`, or unsupported hosts.
The Notice's 3(घ)-पदयोग-११ supports `सरह`.
School grammar 5(अ)(ख) supports `सम्म`.
The school grammar's separate `जस्तो/जस्तै/जत्रो/जसरी` family is preserved.
Both orthography modes and grammar settings use these joining rules.

## Spacing prescriptions versus word structure

The school institutional/topic-spacing rule requires a reviewed complete pair
from 5(आ)(ख). Finding two known nouns inside a word is insufficient evidence for a spacing correction.
`वायुसेवा`, `वायुसेवाको`, `जनसेवा`, and `राज्यव्यवस्था` no longer produce
blanket splits. Explicit prescriptions such as `नेपालसरकार -> नेपाल सरकार`
and `समाजसेवा -> समाज सेवा` remain spelling/spacing errors in the main checker,
independent of the optional grammar toggle.
The source pairs live in `data/rule_inventories/institutional_spacing.tsv`.
Their outer case suffixes stay on the final member.
Diagnostic fields, kinds, and stable category codes are unchanged.
To deliver this fix to client applications, rebuild checker artifacts.
