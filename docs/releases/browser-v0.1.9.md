# Browser artifact v0.1.9

This release matches Python, CLI, iOS, and Android v0.1.6 from one source commit.
It expands Academy `3(क)` vowel rules, `PS-Saisanik` abbreviation and spacing rules,
and inflected-word precision while preserving all public APIs. See the matching
[native release notes](https://github.com/nepalibhasha/varnavinyas/blob/browser-artifact-v0.1.9/docs/releases/native-v0.1.6.md)
for additive C binding details and consumer guidance.

## Rule coverage and checker improvements

- Added verb-sensitive `3(क)` hrasva coverage (`3(क)(अ)-8`, `3(क)(अ)-9`, `3(क)(आ)-7`,
  `3(क)(इ)-8`), including unstripped `न`-initial roots and normalized `पर्‍यो` auxiliaries.
- Generalized `3(क)(आ)-2` medial suffix-family rules, added `3(क)(उ)-1` `-ईय`/`-ईन` medial
  dirgha rules, and migrated 21 rule-backed Section 3 entries out of the correction table.
- Added `PS-Saisanik (छ)` joined and dotted abbreviation vowel normalization (`3(क)-PS-Saisanik-(छ)`),
  `पदयोग (घ)` bound-element joins, and reviewed `दूध`/`बूढो` lexicon overrides.
- Eliminated all 2-step correction cycles across the lexicon by unifying inflected-word
  checking over `AffixAnalysis` `StemSupport` provenance and enforcing bare-to-inflected propagation.
- Fixed false positives across audited text: protected `द्वीप` (`3(क)(अ)-2`), `राति`/`भरि`, and `सुरो`/`सूरो`;
  gated `PS-Saisanik-7(क)-तिर्यक्` on verbal stems (`भानुमा`, `धेनुमा`, `नुमा`); restricted `पदयोग (ञ)` joins to reviewed personal-name components (`एक दिन दुई`, `एक छाक दुध`); and preserved bracketed dictionary abbreviations (`[लि.]`) and inline list numbers.
- Improved lexicon startup and lookup efficiency with zero-copy borrowed FST storage in `kosha`
  and priority winner short-circuiting in `prakriya::derive()`.

## Compatibility and upgrade steps

Existing WASM exports, payload fields, stable category codes, UTF-8 spans,
orthography defaults (`academy-strict`), and API/diagnostic schema versions remain unchanged.
New rules introduce additional `rule_code` citations (`3(क)-PS-Saisanik-(छ)`,
`3(क)(उ)-1`, and verb subrules); map unfamiliar citations through `category_code`.
Keep optional `Variant` diagnostics out of bulk correction and count them separately from errors.

1. Upgrade the browser artifact pin to `v0.1.9`.
2. Compare `git_sha` in `manifest.json` with `source_commit` in the native `v0.1.6` manifests.
3. Rebuild downstream extension bundles and refresh any cached diagnostics.
