//! Borrowed sentence views and lexical evidence for individual tokens.
//! The caller owns tokenization, sentence boundaries and spelling decisions.

use varnavinyas_akshar::{orthographic_lookup_form, split_aksharas};
use varnavinyas_kosha::{WordEntry, kosha, part_of_speech as pos};

use crate::verb_evidence::{self, VerbForm};
use crate::{CASE_SUFFIXES, Case, Features, Number, Person, Tense, split_nominal_endings};

const MAX_TOKEN_CHARS: usize = 128;
const JOINERS: [char; 2] = ['\u{200c}', '\u{200d}'];

/// Finite हुनु forms that link a subject to its complement. The dictionary lists
/// some with a misleading class (थियो as a noun) and omits others, so they are
/// named here.
const COPULAS: &[(&str, Tense, Number)] = &[
    ("छ", Tense::Present, Number::Singular),
    ("छन्", Tense::Present, Number::Plural),
    ("छैन", Tense::Present, Number::Singular),
    ("छैनन्", Tense::Present, Number::Plural),
    ("हो", Tense::Present, Number::Singular),
    ("हुन्", Tense::Present, Number::Plural),
    ("होइन", Tense::Present, Number::Singular),
    ("होइनन्", Tense::Present, Number::Plural),
    ("हुन्छ", Tense::Present, Number::Singular),
    ("हुन्छन्", Tense::Present, Number::Plural),
    ("हुँदैन", Tense::Present, Number::Singular),
    ("हुँदैनन्", Tense::Present, Number::Plural),
    ("थियो", Tense::Past, Number::Singular),
    ("थिए", Tense::Past, Number::Plural),
    ("थिएन", Tense::Past, Number::Singular),
    ("थिएनन्", Tense::Past, Number::Plural),
];

/// Original, half-open UTF-8 byte offsets in the document.
pub trait TokenSpan {
    fn byte_span(&self) -> (usize, usize);
}

/// A single sentence. Indices are local to this slice, offsets are document-wide.
pub struct Sentence<'a, T> {
    source: &'a str,
    tokens: &'a [T],
}

impl<'a, T: TokenSpan> Sentence<'a, T> {
    /// Supply the original document and its ordered, non-overlapping tokens for one sentence.
    pub fn new(source: &'a str, tokens: &'a [T]) -> Self {
        Self { source, tokens }
    }

    pub fn token_count(&self) -> usize {
        self.tokens.len()
    }

    /// Original text between adjacent tokens, never across sentences.
    pub fn gap_after(&self, index: usize) -> Option<&'a str> {
        let (_, end) = self.token(index)?.byte_span();
        let (start, _) = self.token(index + 1)?.byte_span();
        self.source.get(end..start)
    }

    /// Access a token without reconstructing its spelling from a guessed stem.
    pub fn token(&self, index: usize) -> Option<TokenInput<'a>> {
        let (start, end) = self.tokens.get(index)?.byte_span();
        let text = self.source.get(start..end)?;
        (!text.is_empty()).then_some(TokenInput { text, start })
    }

    /// From the first token through the last, excluding surrounding punctuation.
    /// Only the endpoints are checked. The caller orders the intervening tokens.
    pub fn byte_span(&self) -> Option<(usize, usize)> {
        let first = self.token(0)?.byte_span();
        if self.tokens.len() == 1 {
            return Some(first);
        }
        let last = self.token(self.tokens.len() - 1)?.byte_span();
        (first.1 <= last.0).then_some((first.0, last.1))
    }
}

#[derive(Clone, Copy, Debug)]
pub struct TokenInput<'a> {
    text: &'a str,
    start: usize,
}

impl<'a> TokenInput<'a> {
    /// The original source slice covered by this token's byte span.
    pub fn text(&self) -> &'a str {
        self.text
    }

    pub fn byte_span(&self) -> (usize, usize) {
        (self.start, self.start + self.text.len())
    }

    /// Keep every supported headword, copula, nominal and verb reading. An
    /// empty result means we have no evidence, including for tokens beyond the
    /// checker limit. ZWNJ/ZWJ do not affect the result.
    pub fn readings(&self) -> Vec<Reading<'a>> {
        if self.text.chars().nth(MAX_TOKEN_CHARS).is_some() {
            return Vec::new();
        }
        let mut out = Vec::new();
        let word = orthographic_lookup_form(self.text);
        let whole = kosha().lookup(&word);
        if let Some(entry) = whole {
            add_headword(&mut out, entry);
        }
        if let Some(&(_, tense, number)) = COPULAS.iter().find(|(form, ..)| *form == word) {
            out.push(Reading {
                verb_form: Some(VerbForm::Finite),
                features: Features {
                    tense: Some(tense),
                    number: Some(number),
                    person: Some(Person::Third),
                    ..Features::default()
                },
                ..Reading::attested("हुनु", PartOfSpeech::Copula)
            });
        }
        for (lemma, form) in verb_evidence::readings(&word) {
            // The headword reading of an infinitive already covers it.
            if !out
                .iter()
                .any(|r| r.lemma == lemma && r.verb_form == Some(form))
            {
                out.push(Reading {
                    verb_form: Some(form),
                    ..Reading::attested(lemma, PartOfSpeech::Verb)
                });
            }
        }
        add_nominal(
            &mut out,
            self.text.trim_end_matches(JOINERS),
            whole.is_some(),
        );
        out
    }
}

fn add_headword(out: &mut Vec<Reading<'_>>, entry: &WordEntry) {
    for (part, matches) in [
        (PartOfSpeech::Noun, pos::is_noun(entry.pos)),
        (PartOfSpeech::Pronoun, pos::is_pronoun(entry.pos)),
        (PartOfSpeech::Adjective, pos::is_adjective(entry.pos)),
        (PartOfSpeech::Verb, pos::is_verb(entry.pos)),
        (PartOfSpeech::Adverb, pos::is_adverb(entry.pos)),
        (PartOfSpeech::Postposition, pos::is_namayogi(entry.pos)),
        (PartOfSpeech::Conjunction, pos::is_conjunction(entry.pos)),
        (PartOfSpeech::Indeclinable, pos::is_avyaya(entry.pos)),
    ] {
        if matches {
            let infinitive = part == PartOfSpeech::Verb && entry.word.ends_with("नु");
            out.push(Reading {
                verb_form: infinitive.then_some(VerbForm::Infinitive),
                ..Reading::attested(entry.word, part)
            });
        }
    }
}

/// Readings of `text` as a stem with हरू, a case marker, or both.
fn add_nominal<'a>(out: &mut Vec<Reading<'a>>, text: &'a str, is_headword: bool) {
    let Some((stem, plural, case)) = split_nominal_endings(text) else {
        return;
    };
    add_stem(out, text, stem, plural, case, is_headword);
    // The noun नहरु ends like a plural, so नहरुलाई also has the whole stem.
    let base = case.and_then(|_| {
        let (marker, _) = CASE_SUFFIXES
            .iter()
            .find(|(suffix, _)| text.ends_with(suffix))?;
        text.strip_suffix(marker)
    });
    if let Some(base) = base.filter(|base| plural && kosha().lookup(base).is_some()) {
        add_stem(out, text, base, false, case, is_headword);
    }
}

fn add_stem<'a>(
    out: &mut Vec<Reading<'a>>,
    text: &'a str,
    stem: &'a str,
    plural: bool,
    case: Option<Case>,
    is_headword: bool,
) {
    let suffix = &text[stem.len()..];
    let nominal = |lemma, part, support| Reading {
        suffix: Some(suffix),
        features: Features {
            number: plural.then_some(Number::Plural),
            // Preserve the marker even when its grammatical role is unclear.
            case: case.filter(|_| !suffix.ends_with("ले") && !suffix.ends_with("लाई")),
            ..Features::default()
        },
        support,
        ..Reading::attested(lemma, part)
    };

    let entry = kosha().lookup(stem);
    let word = orthographic_lookup_form(stem);
    let long_stem = split_aksharas(&word).len() >= 2;
    if let Some(entry) = entry {
        // सलाई and जुलाई are words of their own, not the rare nouns स and जु
        // with लाई. Pronouns are short by nature, so मलाई keeps its म reading.
        let plausible = long_stem || !is_headword;
        for (part, matches) in [
            (PartOfSpeech::Noun, plausible && pos::is_noun(entry.pos)),
            (PartOfSpeech::Pronoun, pos::is_pronoun(entry.pos)),
            (
                PartOfSpeech::Adjective,
                plausible && pos::is_adjective(entry.pos),
            ),
        ] {
            if matches {
                out.push(nominal(entry.word, part, Support::Attested));
            }
        }
    }
    // Names are often missing from the dictionary. Accept the ending alone only
    // when nothing else explains the word.
    if out.is_empty()
        && !is_headword
        && long_stem
        && word.chars().all(is_word_char)
        && entry.is_none_or(|entry| !pos::is_verb(entry.pos))
        && !split_nominal_endings(&word).is_some_and(|(_, plural, _)| plural)
    {
        out.push(nominal(stem, PartOfSpeech::Noun, Support::EndingOnly));
    }
}

/// Devanagari letters and signs, without digits, dandas or abbreviation signs.
fn is_word_char(ch: char) -> bool {
    matches!(ch, '\u{0900}'..='\u{0963}' | '\u{0971}'..='\u{097F}')
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartOfSpeech {
    Noun,
    Pronoun,
    Adjective,
    Verb,
    Adverb,
    Postposition,
    Conjunction,
    Indeclinable,
    /// Finite forms of हुनु that link a subject to its complement.
    Copula,
}

/// How a reading is supported.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Support {
    /// The lemma is a dictionary headword of this part of speech, or the form
    /// is in a reviewed table.
    Attested,
    /// Only the ending is recognized, as in the name दीपेशलाई.
    EndingOnly,
}

/// A possible interpretation. No reading implies a correction or a unique role.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reading<'a> {
    /// The dictionary form, or the typed stem if `support` is `EndingOnly`.
    pub lemma: &'a str,
    pub part: PartOfSpeech,
    pub verb_form: Option<VerbForm>,
    /// Exact nominal ending from the input, if this reading used a split.
    pub suffix: Option<&'a str>,
    pub features: Features,
    pub support: Support,
}

impl<'a> Reading<'a> {
    fn attested(lemma: &'a str, part: PartOfSpeech) -> Self {
        Self {
            lemma,
            part,
            verb_form: None,
            suffix: None,
            features: Features::default(),
            support: Support::Attested,
        }
    }

    /// Whether this reading carries लाई, which marks direct and indirect objects.
    pub fn is_object_marked(&self) -> bool {
        self.suffix.is_some_and(|suffix| suffix.ends_with("लाई"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    impl TokenSpan for (usize, usize) {
        fn byte_span(&self) -> (usize, usize) {
            *self
        }
    }

    fn readings(text: &str) -> Vec<Reading<'_>> {
        TokenInput { text, start: 0 }.readings()
    }

    #[test]
    fn preserves_all_attested_parts_and_competing_lemmas() {
        let roles = readings("अँधेरो");
        assert!(roles.iter().any(|r| r.part == PartOfSpeech::Noun));
        assert!(roles.iter().any(|r| r.part == PartOfSpeech::Adjective));

        // मलाई is a noun in its own right and can also be म + लाई.
        let possible = readings("मलाई");
        assert!(
            possible
                .iter()
                .any(|r| r.lemma == "मलाई" && r.part == PartOfSpeech::Noun && r.suffix.is_none())
        );
        assert!(possible.iter().any(|r| r.lemma == "म"
            && r.part == PartOfSpeech::Pronoun
            && r.suffix == Some("लाई")
            && r.features.case.is_none()));
    }

    #[test]
    fn only_assigns_features_supported_by_the_ending() {
        let bare = readings("किताब");
        assert_eq!(bare.len(), 1);
        assert_eq!(bare[0].features.number, None);
        assert_eq!(bare[0].features.case, None);

        let words = readings("किताबहरूमा");
        assert_eq!(words.len(), 1);
        assert_eq!(words[0].lemma, "किताब");
        assert_eq!(words[0].suffix, Some("हरूमा"));
        assert_eq!(words[0].features.number, Some(Number::Plural));
        assert_eq!(words[0].features.case, Some(Case::Locative));
        assert_eq!(readings("रामले")[0].features.case, None);
        assert_eq!(readings("पछि")[0].part, PartOfSpeech::Postposition);
        assert_eq!(readings("पठाउनु")[0].part, PartOfSpeech::Verb);
    }

    #[test]
    fn dwara_preserves_nominal_evidence_across_joiners_and_plurals() {
        for (word, lemma, suffix, number) in [
            ("परिषद्द्वारा", "परिषद्", "द्वारा", None),
            ("संसद्\u{200c}द्वारा", "संसद्", "द्वारा", None),
            ("शिक्षकहरूद्वारा", "शिक्षक", "हरूद्वारा", Some(Number::Plural)),
        ] {
            let candidates = readings(word);
            assert!(
                candidates.iter().any(|r| r.part == PartOfSpeech::Noun
                    && r.lemma == lemma
                    && r.suffix == Some(suffix)
                    && r.features.number == number
                    && r.features.case == Some(Case::Instrumental)),
                "{word}: {candidates:?}"
            );
        }
    }

    #[test]
    fn unknown_or_unsupported_inputs_do_not_acquire_a_role() {
        assert!(readings("किताबहरूहरूमा").is_empty());
        assert!(readings("पठाउनुहरू").is_empty());
        for word in ["", "कखगघङ", "abc", "।", "123लाई", "१२३लाई", "abcमा"]
        {
            assert!(readings(word).is_empty(), "{word:?}: {:?}", readings(word));
        }
        assert!(readings(&"क".repeat(4400)).is_empty());
    }

    #[test]
    fn unlisted_stems_report_weaker_support() {
        for (word, stem, number) in [
            ("दीपेशलाई", "दीपेश", None),
            ("दीपेशहरूलाई", "दीपेश", Some(Number::Plural)),
            ("झझझझझझमा", "झझझझझझ", None),
        ] {
            let found = readings(word);
            assert_eq!(found.len(), 1, "{word}: {found:?}");
            assert_eq!(found[0].support, Support::EndingOnly);
            assert_eq!((found[0].lemma, found[0].features.number), (stem, number));
        }
        // An attested reading leaves no room for a guessed stem.
        assert!(
            readings("पठाएको")
                .iter()
                .all(|r| r.support == Support::Attested && r.part == PartOfSpeech::Verb)
        );
    }

    #[test]
    fn a_headword_that_only_looks_inflected_is_not_an_object() {
        for word in ["सलाई", "दियासलाई", "जुलाई"] {
            let found = readings(word);
            assert!(!found.is_empty(), "{word}");
            assert!(
                !found.iter().any(Reading::is_object_marked),
                "{word}: {found:?}"
            );
        }
    }

    #[test]
    fn every_nominal_headword_can_be_marked_as_an_object() {
        // The dictionary labels उनी, सबै and राजु as adjectives.
        for word in ["उनीहरूलाई", "सबैलाई", "राजुलाई", "नहरुलाई", "मलाई", "यसलाई"]
        {
            let found = readings(word);
            assert!(
                found.iter().any(Reading::is_object_marked),
                "{word}: {found:?}"
            );
        }
        let lex = kosha();
        let mut checked = 0;
        for line in include_str!("../../../data/headwords.tsv").lines().skip(1) {
            let Some((stem, part)) = line.split_once('\t') else {
                continue;
            };
            let word = format!("{stem}लाई");
            if !(pos::is_noun(part) || pos::is_pronoun(part) || pos::is_adjective(part))
                || stem.contains(char::is_whitespace)
                || lex.lookup(stem).is_none_or(|entry| entry.pos != part)
                || lex.lookup(&word).is_some()
                || word.chars().count() > MAX_TOKEN_CHARS
            {
                continue;
            }
            let found = readings(&word);
            assert!(
                found.iter().any(Reading::is_object_marked),
                "{word}: {found:?}"
            );
            checked += 1;
        }
        assert!(checked > 50_000, "only {checked} headwords were checked");
    }

    #[test]
    fn copulas_do_not_depend_on_dictionary_labels() {
        for &(form, tense, number) in COPULAS {
            // A joiner is only typed after a final halanta.
            let joiners: &[&str] = if form.ends_with('्') {
                &["", "\u{200c}", "\u{200d}"]
            } else {
                &[""]
            };
            for word in joiners.iter().map(|joiner| format!("{form}{joiner}")) {
                let found = readings(&word);
                let copula = found
                    .iter()
                    .find(|r| r.part == PartOfSpeech::Copula)
                    .unwrap_or_else(|| panic!("{word:?}: {found:?}"));
                assert_eq!(copula.lemma, "हुनु");
                assert_eq!(copula.features.tense, Some(tense));
                assert_eq!(copula.features.number, Some(number));
            }
        }
    }

    #[test]
    fn verb_readings_name_their_infinitive() {
        for (word, lemma, form) in [
            ("पठायो", "पठाउनु", VerbForm::Finite),
            ("पठाइन्\u{200c}", "पठाउनु", VerbForm::Finite),
            ("पठाएको", "पठाउनु", VerbForm::Participle),
            ("टिकाऊ", "टिकाउनु", VerbForm::Imperative),
            ("नपठाऊ", "पठाउनु", VerbForm::Imperative),
            ("खाऊ", "खानु", VerbForm::Imperative),
        ] {
            let found = readings(word);
            assert!(
                found.iter().any(|r| r.part == PartOfSpeech::Verb
                    && r.lemma == lemma
                    && r.verb_form == Some(form)),
                "{word:?}: {found:?}"
            );
        }
        let infinitive = readings("पठाउनु");
        assert_eq!(infinitive.len(), 1, "{infinitive:?}");
        assert_eq!(infinitive[0].verb_form, Some(VerbForm::Infinitive));
        for word in ["टिकाउ", "पढऊ", "गरऊ", "घाऊ", "ऊ"] {
            assert!(
                !readings(word)
                    .iter()
                    .any(|r| r.verb_form == Some(VerbForm::Imperative)),
                "{word}"
            );
        }
    }

    #[test]
    fn trailing_joiners_stay_in_the_source_span() {
        let text = "छन्\u{200c}";
        let spans = [(0, text.len())];
        let token = Sentence::new(text, &spans).token(0).unwrap();
        assert!(!token.readings().is_empty());
        assert_eq!(token.text(), text);
        assert_eq!(token.byte_span(), spans[0]);
    }

    #[test]
    fn sentence_span_requires_ordered_disjoint_endpoints() {
        let text = "abcdefgh";
        assert_eq!(Sentence::new(text, &[(2, 6)]).byte_span(), Some((2, 6)));
        assert_eq!(
            Sentence::new(text, &[(0, 3), (3, 8)]).byte_span(),
            Some((0, 8))
        );
        for spans in [[(0, 6), (2, 4)], [(0, 6), (2, 8)], [(4, 8), (0, 4)]] {
            assert_eq!(Sentence::new(text, &spans).byte_span(), None, "{spans:?}");
        }
    }

    #[test]
    fn gaps_require_two_valid_non_overlapping_tokens() {
        let text = "राम घर";
        let end = "राम".len();
        let start = end + 1;
        let left = (0, end);
        let right = (start, text.len());
        assert_eq!(Sentence::new(text, &[left, right]).gap_after(0), Some(" "));
        let joined = "रामघर";
        assert_eq!(
            Sentence::new(joined, &[left, (end, joined.len())]).gap_after(0),
            Some("")
        );
        for spans in [
            [(end, end), right],
            [left, (start, start)],
            [(1, end), right],
            [left, (start, text.len() + 1)],
            [left, (3, text.len())],
        ] {
            assert_eq!(Sentence::new(text, &spans).gap_after(0), None, "{spans:?}");
        }
    }

    #[test]
    fn empty_or_invalid_offsets_do_not_panic() {
        let text = "राम";
        let empty = Sentence::new(text, &[] as &[(usize, usize)]);
        assert_eq!(empty.byte_span(), None);
        let spans = [(0, 0), (1, 3), (3, 99)];
        let sentence = Sentence::new(text, &spans);
        for i in [0, 1, 2, usize::MAX] {
            assert!(sentence.token(i).is_none());
        }
        assert!(sentence.gap_after(usize::MAX).is_none());
    }
}
