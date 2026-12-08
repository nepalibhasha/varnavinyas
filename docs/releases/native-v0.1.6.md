# Python, CLI, iOS, and Android v0.1.6

This release matches browser artifact v0.1.9 from one source commit.
Python, CLI, and UniFFI package versions are `0.1.6`. Mobile archives include
matching generated Swift/Kotlin bindings, native libraries, manifests, checksums,
evaluation harnesses, and shared diagnostic/origin fixtures.

## Behavior and engine changes

- **Expanded orthography coverage**: adds `3(क)` verb-sensitive hrasva rules (`अ-8`, `अ-9`,
  `आ-7`, `इ-8`), generalized `3(क)(आ)-2` medial suffix-family rules, `3(क)(उ)-1` `-ईय`/`-ईन` medial
  dirgha rules, `PS-Saisanik (छ)` joined/dotted abbreviation vowel normalization, `पदयोग (घ)`
  bound-element joins, expanded `samasa` entries across all 6 compound types, and `दूध`/`बूढो` overrides.
- **No two-step cycles found in the full-lexicon audit**: unifies inflected-word checking over `AffixAnalysis` `StemSupport`
  provenance, closes `कामा`/double-vibhakti and short-stem dirgha loops, and keeps flagged stems
  propagating cleanly across inflections.
- **False-positive fixes from dictionary audits**: preserves attested headwords (`द्वीप`, `राति`, `भरि`, `सुरो`/`सूरो`),
  requires verbal evidence for `PS-Saisanik-7(क)-तिर्यक्` (`भानुमा`, `धेनुमा`, `नुमा`), backs
  `पदयोग (ञ)` middle-name joins with reviewed personal-name components (`एक दिन दुई`, `एक छाक दुध`),
  and guards bracketed dictionary abbreviations (`[लि.]`) and inline numbered list markers.
- **Performance**: borrows prebuilt FST assets zero-copy in `kosha` and short-circuits `prakriya::derive()`
  on settled priority winners.

The separately deployed web UI adds reference targets for `PS-Saisanik (छ)` abbreviations and
`पदयोग (घ)` bound elements alongside its existing strict/editorial controls.

## Consumer handling and compatibility

Existing calls, enum members, diagnostic payload fields, stable category codes,
orthography defaults (`academy-strict`), punctuation defaults, and span conventions are preserved.
API and diagnostic schema versions remain unchanged. The C binding adds
`varnavinyas_classify_with_provenance` while keeping `varnavinyas_classify` unchanged.
Consumers should map unfamiliar `rule_code` strings through `category_code` rather than hardcoding a closed list.

Present reviewed `Variant` diagnostics as optional forms, count them separately from errors,
and exclude them from bulk correction. Preserve existing handling for `Ambiguous` suggestions
and `samasa-heuristic` information.

1. Upgrade native packages and browser artifacts together (`native v0.1.6` with `browser v0.1.9`).
2. Compare `source_commit` in native `manifest.json` files with browser `git_sha`, and verify SHA-256 checksums.
3. Install generated Swift/Kotlin bindings together with their matching native libraries.
4. Rebuild consumer bundles and refresh any cached or precomputed diagnostics.

Python wheels are distributed through GitHub Releases, not PyPI.

## Evaluation

The packages share 44 diagnostic fixtures and eight origin fixtures evaluated across browser,
installed Python, CLI, and generated Swift/Kotlin host bindings. iOS additionally type-checks
generated Swift against the simulator SDK.

iOS includes arm64 device and arm64/x86_64 simulator XCFramework libraries.
Android includes arm64-v8a, armeabi-v7a, and x86_64 native libraries. These are
offline evaluation packages; device loading and client UI behavior still require
consumer integration tests.
