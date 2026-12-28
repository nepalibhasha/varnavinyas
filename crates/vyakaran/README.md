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

- `StubAnalyzer` -> explicit placeholder that returns `NotImplemented`
- `RuleBasedAnalyzer` -> feature-gated MVP implementation
- `verb_evidence::form_for_infinitive` -> lightweight, lexically supported
  readings behind `verb-evidence`, independent of the full MVP analyzer.
  It recognizes reviewed regular आउनु inflections (for example
  `पठाइन्`, `पठाइयो`, `पठाउँछ` from `पठाउनु`) and one negative न prefix.
  Endings are source-reviewed in `data/rule_inventories/regular_aaunu_verb_forms.tsv`.
  This is evidence for a possible reading, not a unique sentence role,
  gender/agreement decision or spelling correction.

- `sentence::SentenceReadings` -> possible readings for each word of one
  sentence, behind the same `verb-evidence` feature. See below.

### Sentence readings

`SentenceReadings::new` takes tokens that borrow the source text and carry byte
spans. The caller tokenizes the text and limits the tokens to one sentence. Each
word keeps every supported `Reading`: a word class, lemma, verb form, case and
number.

- Competing readings are all kept. `मलाई` is the noun "cream" and the pronoun
  `म` with `लाई`.
- A word without evidence has no readings. `is_unknown()` reports this.
- `Support::EndingOnly` marks a stem that is not in the dictionary, such as the
  name in `दीपेशलाई`.
- The case table labels `लाई` as `Dative`, although it also marks direct
  objects. `may_be_object()` covers both uses.

The module does not choose a reading, find phrases or clauses, or suggest
spellings. `parikshak` combines the readings with its own reviewed frames; the
first use is the `टिकाउ`/`टिकाऊ` check. Only the reviewed regular `आउनु` endings,
commands in `-ऊ` and infinitives give verb readings, so many finite verbs are
still unknown.

## Example

```rust
use varnavinyas_vyakaran::{MorphAnalyzer, StubAnalyzer};

let analyzer = StubAnalyzer;
let result = analyzer.analyze("नेपाल");
assert!(result.is_err());
```

That example shows the current state honestly: the abstraction is in place, but the grammar engine is still maturing.

## Used By

- always-on contextual verb evidence and optional grammar-pass logic in
  `varnavinyas-parikshak`
- future deeper linguistic analysis paths

## Current Limits

- This crate is still early-stage compared with the orthography stack.
- It should be treated as an evolving framework, not yet a complete grammar authority.

## Status

Experimental but architecturally important.
