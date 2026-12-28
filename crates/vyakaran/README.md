# varnavinyas-vyakaran

Grammar and morphology analysis framework for Nepali.

## What This Crate Owns

This crate is intended to handle grammatical analysis beyond orthographic correction. Its domain includes:

- morphological analysis
- grammatical feature assignment
- case/number/gender/person/tense-related interpretation

It is the natural home for deeper grammar-aware reasoning that should not live in `parikshak` heuristics forever.

## Main Concepts

The crate defines:

- grammatical categories such as `Gender`, `Number`, `Case`, `Person`, `Tense`
- `Features` -> a container for grammatical properties
- `MorphAnalysis` -> structured analysis output
- `MorphAnalyzer` -> trait for analyzers

## Current Implementations

- `sentence::Sentence` borrows the original document and a slice of tokens
  for one sentence. Enable `sentence-evidence` to use it independently of
  `vyakaran-mvp`. The caller supplies the boundaries and implements
  `TokenSpan` with UTF-8 byte offsets into the document.
- `StubAnalyzer` -> explicit placeholder that returns `NotImplemented`
- `RuleBasedAnalyzer` -> feature-gated MVP implementation
- `verb_evidence::form_for_infinitive` -> lightweight, lexically supported
  readings behind `verb-evidence`, independent of the full MVP analyzer.
  It recognizes reviewed regular आउनु inflections (for example
  `पठाइन्`, `पठाइयो`, `पठाउँछ` from `पठाउनु`) and one negative न prefix.
  Endings are source-reviewed in `data/rule_inventories/regular_aaunu_verb_forms.tsv`.
  This is evidence for a possible reading, not a unique sentence role,
  gender/agreement decision or spelling correction.

## Sentence evidence

Token indices start at zero in each sentence. Token spans keep the original
document offsets. The sentence view reads the original spelling, including
explicit joiners, and exposes the text between adjacent tokens.

Call `TokenInput::readings()` only when a rule needs lexical evidence.
For example, `मलाई` has both a noun reading and a possible pronoun reading
with lemma `म` and suffix `लाई`. The marker alone leaves the case open.
In `किताबहरूमा`, the suffix supports plural number and locative case.

Readings currently cover dictionary parts of speech and a single plural
marker, case marker, or both in that order. Unknown forms and tokens longer
than 128 characters return no readings. An empty result says nothing about
spelling correctness. The caller decides how to use competing readings.

## Analyzer example

```rust
use varnavinyas_vyakaran::{MorphAnalyzer, StubAnalyzer};

let analyzer = StubAnalyzer;
let result = analyzer.analyze("नेपाल");
assert!(result.is_err());
```

That example shows the current state honestly: the abstraction is in place, but the grammar engine is still maturing.

## Used By

- always-on sentence and verb evidence and optional grammar-pass logic in
  `varnavinyas-parikshak`
- future deeper linguistic analysis paths

## Current Limits

- This crate is still early-stage compared with the orthography stack.
- It should be treated as an evolving framework, not yet a complete grammar authority.

## Status

Experimental but architecturally important.
