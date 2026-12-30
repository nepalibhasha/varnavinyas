# varnavinyas-prakriya

Core orthographic correction engine with rule tracing.

For a high-level description of the crate’s design and module ownership, see
[`ARCHITECTURE.md`](./ARCHITECTURE.md).

## What This Crate Owns

This crate answers the question: “Given a word form, what is the correct standard form, and why?”

It is the rule engine behind word-level correction and is responsible for:

- looking up authoritative corrections from the static correction table
- applying pattern-based orthographic rules when no direct table entry exists
- loading small provenance-checked rule inventories for cited example families
- returning a trace of which rule fired and how the output was derived

This is the closest thing the workspace has to a central normative orthography engine.

## Main APIs

- `derive(&str)` -> derive the standard form and a step trace
- `analyze(&str)` -> word analysis with rule notes
- `collect_rule_hits(&str)` -> collect all applicable rule hits before winner selection
- `is_in_correction_table(&str)` -> quick check for known incorrect forms

## Examples

### Derive the standard form

```rust
use varnavinyas_prakriya::derive;

let result = derive("राजनैतिक");
assert_eq!(result.output, "राजनीतिक");
assert!(!result.steps.is_empty());
```

Typical outcomes:

```text
राजनैतिक -> राजनीतिक   (correction-table path)
सूमार्ग   -> सुमार्ग     (pattern-rule path, 3(क)(अ)-1)
```

This distinction matters because table-backed forms are authoritative overrides,
while pattern-backed forms are derived from numbered Academy rules.

### Check whether a known incorrect form is table-backed

```rust
use varnavinyas_prakriya::is_in_correction_table;

assert!(is_in_correction_table("राजनैतिक"));
```

## Internal Structure

The rule engine is layered:

```text
input token
  ↓
correction table
  ↓
pattern rules + compiled inventories
  ↓
winner selection
  ↓
Prakriya + Explanation
```

- correction table lookup first
- pattern rules second
- “already correct” fallback last

Some pattern-rule modules compile schema-checked TSV inventories from
`data/rule_inventories/`. These inventories are for cited, reviewed example
families and are validated by parser tests in the owning rule module.

Pattern rules are registered via a domain-oriented registry:

- `niyama_registry::varna_vinyasa_rules()` for Academy orthography families
- `niyama_registry::usage_fix_rules()` for later cleanup-style rules

Runtime dispatch is assembled in `runtime.rs`, which merges those registry
groups, sorts them by priority, and caches the result for repeated correction.

Within `src/`, implementation is organized by domain:

- `varna_vinyasa/` -> Academy orthography families
  - `hrasva_dirgha` -> `(क) ह्रस्वदीर्घ वर्ण र मात्रा ...`
  - `chandrabindu_shirbindu` + `panchham` -> `(ख) चन्द्रविन्दु/शिरविन्दु/पञ्चम`
  - `ustai_ucharan_varnaharu` -> `(ग) श/ष/स, ऋ/रि, ब/व, य/ए, क्ष/छ्य, ज्ञ/ग्या`
  - `halanta_ra_ajanta` -> `(ङ) हलन्त र अजन्त`
  - `aadhi_vriddhi` -> `(क)` sub-rule path for आदिवृद्धि cases
- `usage_fixes/` -> later cleanup-style rules such as Section 4 shuddha/ashuddha fixes
- `model/` -> core derivation types such as `Prakriya`, `Rule`, `RuleSpec`, and `Step`
- `explanation.rs` -> shared outward-facing `Explanation` model used by analysis and diagnostics
- `runtime.rs` -> pattern-rule dispatch assembly and caching
- `data/rule_inventories/*.tsv` -> provenance-checked inventories compiled
  into selected rule modules

## Crate Boundary (Important)

`prakriya` is intentionally word-centric: `derive(&str)` takes one token and returns one token-level correction path.

Rules that require multi-word context (especially most of Section 3 `(घ) पदयोग र पदवियोगसम्बन्धी नियम`) are implemented in `varnavinyas-parikshak` text-level passes, not inside `prakriya`.

Practical implication:

- keep token-level deterministic transforms in `prakriya`
- keep phrase/sentence boundary decisions in `parikshak`
- do not force context-sensitive spacing logic into `derive(&str)` unless we redesign the API

Example:

```text
prakriya handles:   सूमार्ग -> सुमार्ग
parikshak handles:  text-level join/split and punctuation diagnostics
```

## Rule Coverage Snapshot

`prakriya` owns token-level Academy Section 3 rule families. Current coverage is intentionally conservative where lexical, semantic, or verb-context signals are still weak.

### Section 3 `(क)` Hrasva/Dirgha

Owned by `src/varna_vinyasa/hrasva_dirgha.rs` and `src/varna_vinyasa/hrasva_dirgha/{a,aa,i,u,uu}.rs`.

Implemented highlights:

- `3(क)(अ)-1..13`: initial hrasva families for prefixes, `द्वि/त्रि`, names, aagantuk forms, pronouns, adjectives, numbers, halanta roots (`किन्`), finite/participial verbs (`दिन्छ`), avyaya, onomatopoeic words, tadbhav/deshaj/aagantuk fallback, and tatsam + Nepali suffixes.
- `3(क)(आ)-1..10`: medial hrasva families (including suffix-family generalization and active/passive verb forms `-उन्`/`-उँछ`/`-इस्`/`-इन्छ`).
- `3(क)(ई)-1..2`: initial dirgha preservation for bare and prefixed Sanskrit/tatsam stems (`भूमि`, `सुसूचित`) and `सु`-upasarga `उ->ऊ` forms (`सूक्ति`).
- `3(क)(उ)-1..2`: medial dirgha preservation for suffix and suffix-family patterns.
- `3(क)(इ)-1..9`: final hrasva families (including `-आइँ`/`-याइँ` forms like `मुख्याइँ`/`लडाइँ`, attached `-देखि` vibhakti, and `-नू+aux`/`-छू` verb forms).
- `3(क)(ऊ)-1,2,3,5,7,8,9,11,12,13,14,15,16`: final dirgha families implemented directly or through shared final-class helpers.

Known gaps:

- `(क)(इ)-8` keeps bare imperatives such as `पढ्नू` and `जानू` long per the school grammar, and `3(क)(इ)-6` leaves ambiguous bare homographs such as `लागी`/`देखी` unflagged without syntax context.
- `(क)(ऊ)-4/-6` now have reviewed source-example coverage; generalizing beyond
  those examples still needs stronger POS or semantic metadata. `(क)(ऊ)-10`
  still needs grammatical context when both spellings are valid lexical words.
- Some numbered classes still rely on conservative attested-family logic rather than full derivational analysis.

The PS-Saisanik tatsam final-उ `(छ)` examples are an exact reviewed inventory
in `data/rule_inventories/ps_final_u_hrasva.tsv`. They correct forms such as
`प्रभू -> प्रभु`, `साधू -> साधु`, and `श्रद्धालू -> श्रद्धालु`, and explain the
accepted short-vowel forms. This does not shorten arbitrary ऊ-ending words;
imperatives and long-vowel neighbors retain their existing guards.

`data/rule_inventories/final_ii_semantic_classes.tsv` records 33 unique printed
examples for Notice `3(क)(ऊ)-4` (feminine adjectives), `-6` (inanimate nouns),
and PS hrasva/dirgha `(थ)` (inanimate nouns and its four listed animate nouns). The exact source class supplies
both the correction citation and accepted-form explanation, including missed
forms `चुच्चि -> चुच्ची` and `फर्सि -> फर्सी`. Broad adjective/dictionary fallbacks
back off for these examples. This is a reviewed semantic inventory, not a
classifier that infers gender or animacy from the final vowel or raw POS tags.

Final ई is also valid in the school grammar's feminine predicates `(ब)` and
एर-equivalent converbs `(भ)`. Supported verb forms such as `मिलाई`, `पकाई`,
`बनाई`, and `नभई` are preserved, even when a short nominal form is attested.
The explicit nominal example `गराई -> गराइ` retains its word-level default.
Short nouns such as `मिलाइ`, `कमाइ`, and `पढाइ` cannot be diagnosed as verb
misspellings without grammatical context; spelling alone does not resolve that
ambiguity. Unsupported short verb spellings such as `दिइ` and `नभइ` are
corrected using supported infinitive evidence under PS `(ब)/(भ)`; attested
nouns/adverbs `भइ`, `पारि`, and `लेखि` retain their own meanings. The long case
ending `लाई`, including `मलाई`, is preserved.

Final ऊ is valid in commands and wishes under PS `(म)`. Forms such as `खाऊ`,
`देखाऊ`, and `नदेखाऊ` are accepted when the stem ends in a vowel and the
dictionary has the `-नु` or `-उनु` verb. Consonant stems (`पढऊ`) are not commands.
Stems that change their vowel, such as `देऊ`, `लेऊ`, `होऊ`, `रोऊ`, `धोऊ`, and
`छोऊ`, are not recognized yet. Seven of them, such as `टिकाऊ` and `घेराऊ`, also give an `Ambiguous`
suggestion for the short noun or adjective (`टिकाउ`, `घेराउ`), because the sources
list that short form by name. Other dictionary matches do not, so `बचाऊ` gives no
suggestion for `बचाउ`. A plural or case ending rules out the
command, so `घेराऊको -> घेराउको` stays an `Error`. A particle does not, and both
parts of `पठाऊपनि` keep their spelling. The source-listed short commands `खाउ`,
`जाउ`, and `गाउ`, and their negatives, give an `Ambiguous` suggestion for the long
form.

### Section 3 `(ख)` Chandrabindu / Shirbindu / Panchham

Owned by `src/varna_vinyasa/chandrabindu_shirbindu.rs`, `src/varna_vinyasa/chandrabindu_shirbindu/*`, and `src/varna_vinyasa/panchham.rs`.

Implemented highlights:

- `3(ख)(आ)-1`: tatsam `ँ` -> `ं` normalization.
- `3(ख)(आ)-2..4`: chandrabindu handling for first-person/nasal verb forms, `...दा/दै`, and `...छ/थ` patterns.
- `3(ख)(अ)-2`: panchham substitution before class consonants.
- `3(ख)(अ)-3`: guarded non-tatsam over-Sanskritized `ञ्/ण्` conjunct normalization.

Known gaps:

- Broader over-Sanskritized non-tatsam variants still need safer inference.
- More notice-example parity should be added through fixtures.

### Section 3 `(ग)` Similar-Sounding Letters

Owned by `src/varna_vinyasa/ustai_ucharan_varnaharu.rs` and its submodules.

Implemented rule families:

- `rule_sibilant` for श/ष/स.
- `rule_ri_kri` for ऋ/रि and कृ/क्रि.
- `rule_ba_va` for ब/व, including the TSV-backed `PS-Saisanik` Sanskrit व-to-ब inventory.
- `rule_ya_e` for य/ए.
- `rule_ksha_chhya` for क्ष/छ्य.
- `rule_gya_gyan` for ज्ञ/gya variants.
- `rule_competing_spelling` for words where the श/ष/स or क्ष/छ rule may have changed
  the wrong letter. When a headword is closer (one vowel length, or न for ण), it
  gives an `Ambiguous` suggestion instead of an `Error`: `पछी -> पछि`, `गनेश -> गणेश`.
  The rule's own word (`पक्षी`, `गनेस`) stays available as an alternate. The
  reviewed pairs `इक्षा -> इच्छा` and `शहिद -> सहिद` stay errors, but `इक्षित` is
  ambiguous (`ईक्षित` or `इच्छित`). The engine drops this suggestion when a
  higher-priority `Error` already gives the same word, as in `शान्ती -> शान्ति`.

Known gaps:

- Full subsection granularity and exception handling.
- Better acceptance of valid dhatu + प्रत्यय/रूप paradigms before fallback suggestions.
- Broader derivational family handling with stronger false-positive guards.

### Section 3 `(ङ)` Halanta / Ajanta

Owned by `src/varna_vinyasa/halanta_ra_ajanta.rs` and its submodules.

Implemented highlights:

- Halanta numbered subrules: `3(ङ)-1,2,3,4`.
- Ajanta numbered subrules: `3(ङ)-अजन्त-1..8`, backed by
  `data/rule_inventories/ajanta_halanta.tsv` for exact cited examples.
- `PS-Saisanik` `3(ग)` loanword-ajanta examples such as `कोट् -> कोट`,
  `टेलिफोन् -> टेलिफोन`, and `रिजल्ट् -> रिजल्ट`.
- Dedicated halanta and ajanta functions orchestrated by `rule_halanta`.

Known gaps:

- Sentence-level intent/context disambiguation is only partially modeled.
- Productive verb paradigms need more lexical validation.

### Section 3 `(च)` Lipi-Specific Notes

This subsection primarily describes glyph forms, conjunct writing, डिको and
three-tier script layout. Textual conjunct inspection belongs to `akshar`;
handwriting and font layout belong to rendering/teaching. It does not require
a dedicated automatic spelling-rule module. Meaning-dependent pairs such as
फूल/फुल likewise remain accepted until context supports a choice.

## Correction Table Audit

`src/correction_table.rs` is not meant to become a second rule engine.

Current inventory:

- total correction-table entries: 58
- `Rule::ShuddhaAshuddha(...)` entries: 38
- `Rule::VarnaVinyasNiyam(...)` entries: 19
  - 6 have pattern-rule parity but remain table-backed for pinned fixtures, arbitration specificity, or broad-fallback avoidance (`संघीय`, `सम्धिनि`, `तिथीमीति`, `मीलेको`, `मूखमा`, `हरु`; run `cargo test -p varnavinyas-prakriya audit_section3_correction_table_pattern_parity -- --ignored --nocapture` to inspect)
  - 13 have no single-pass pattern-rule hit yet (`आउछ`, `छेत्र`, `जान्छौ`, `पीरो`, `पूतली`, `बगैचा`, `बिद्वान`, `भनीन`, `भाई`, `मीठो`, `वगैचामा`, `विवेकशिल`, `सन्सारमा`)
- `Rule::Vyakaran(...)` stopgaps: 1

Current policy:

- keep explicit Section 4 shuddha/ashuddha entries in the table
- migrate rule-backed Section 3 entries out when rule-path parity and winner selection are strong enough
- document temporary stopgaps with a removal or replacement path

Known rule-backed fixtures that now flow through rule paths instead of direct table entries:

- Section 4 / earlier migrations: `संसद`, `परिषद`, `फाउण्डेसन`, `झण्डा`, `इण्डिया`
- Section 3 migrations: `व्यवहारिक`, `दैनीकी`, `अनुभूती`, `खुर्सानि`, `पहाडि`, `भनि`, `स्वीकार्नु`, `पूर्वेली`, `पुर्वी`, `पुर्वीय`, `सिँह`, `सँवाद`, `सासन`, `सेष`, `एशिया`, `रिषि`, `रितु`, `क्रिति`, `रिषिमुनि`, `एथार्थ`, `यकता`, `लछ्य`, `इक्षा`

Tracked stopgaps and holdouts:

- `अध्यन -> अध्ययन`: currently a `Rule::Vyakaran("kosha")` stopgap. It needs source confirmation or a genuine niyama-backed path.
- `बिद्वान -> विद्वान्`: still needs the correction table because current rule evaluation does not compose `3(ग)(आ)` ब/व with `3(ङ)` halanta into one winning output.
- `भएकोमा -> भएकामा`: currently table-backed because lower-level `prakriya` gold coverage expects a direct derivation path, while generalized `तिर्यक्` handling lives in `parikshak`.

## Multi-Step Derivation Policy

`derive()` deliberately does not run a fixpoint loop over rule outputs yet.
Composition cases stay table-backed until chained behavior can be arbitrated
without surprising callers.

Do not remove a correction-table entry just because each component rule exists.
Remove it only when:

- the composed output is produced by an explicit, tested derivation path
- winner stability tests show `derive()` still returns the intended top result
- duplicate-hit suppression keeps alternate reasons readable
- corpus snapshot diffs show no unexpected false-positive expansion

The current known composition holdout is `बिद्वान -> विद्वान्` (`ब/व` plus
halanta). It should remain finite and table-backed until multi-step composition
has a resolver underneath it.

## Used By

- `varnavinyas-parikshak`
- `varnavinyas-bindings-wasm`
- other consumer crates that need word-level correction or explanation

## Current Limits

- Pattern rule arbitration is first-match by priority, not a full multi-candidate resolution engine.
- `derive()` stays single-winner even though `collect_rule_hits()` can expose alternate applicable reasons.
- The correction table is authoritative but still finite; coverage grows as curated source material grows.

## Status

Core rule engine under active expansion.

Bare verb-root/imperative pairs such as `हेर` / `हेर्` are context-dependent.
`derive()` preserves both; `analyze()` explains Academy 3(ङ)-1 and
3(ङ)-अजन्त-3 without proposing a context-free replacement.

The ई-suffix explanation uses reviewed root/output pairs from
`data/rule_inventories/ii_suffix_derivatives.tsv`. Mechanical suffix stripping
is not derivational evidence. Morphology also protects pronouns such as हामी
unless their own dictionary metadata explicitly records the suffix derivation
(as it does for तिनी [तिन+ई]). Pronoun corrections retain their own source rule
and suppress generic final-vowel explanations for the same correction.
