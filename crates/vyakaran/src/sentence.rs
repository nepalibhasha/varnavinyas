//! Borrowed sentence views and lexical evidence for individual tokens.
//! The caller owns tokenization, sentence boundaries and spelling decisions.

use varnavinyas_kosha::{WordEntry, kosha, part_of_speech as pos};

use crate::{Features, Number, split_nominal_endings};

const MAX_TOKEN_CHARS: usize = 128;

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

    /// Keep all supported headword and nominal readings. An empty result
    /// means we have no evidence, including for tokens beyond the checker limit.
    pub fn readings(&self) -> Vec<Reading<'a>> {
        if self.text.chars().nth(MAX_TOKEN_CHARS).is_some() {
            return Vec::new();
        }
        let mut out = Vec::new();
        let lex = kosha();
        if let Some(entry) = lex.lookup(self.text) {
            add_readings(&mut out, entry, None, Features::default());
        }
        if let Some((stem, plural, case)) = split_nominal_endings(self.text) {
            if let Some(entry) = lex.lookup(stem) {
                let suffix = &self.text[stem.len()..];
                // Preserve the marker even when its grammatical role is unclear.
                let features = Features {
                    number: plural.then_some(Number::Plural),
                    case: case.filter(|_| !suffix.ends_with("ले") && !suffix.ends_with("लाई")),
                    ..Features::default()
                };
                add_readings(&mut out, entry, Some(suffix), features);
            }
        }
        out
    }
}

fn add_readings<'a>(
    out: &mut Vec<Reading<'a>>,
    entry: &WordEntry,
    suffix: Option<&'a str>,
    features: Features,
) {
    let mut add = |part, matches| {
        if matches {
            out.push(Reading {
                lemma: entry.word,
                part,
                suffix,
                features,
            });
        }
    };
    add(PartOfSpeech::Noun, pos::is_noun(entry.pos));
    add(PartOfSpeech::Pronoun, pos::is_pronoun(entry.pos));
    add(PartOfSpeech::Adjective, pos::is_adjective(entry.pos));
    if suffix.is_none() {
        add(PartOfSpeech::Verb, pos::is_verb(entry.pos));
        add(PartOfSpeech::Adverb, pos::is_adverb(entry.pos));
        add(PartOfSpeech::Postposition, pos::is_namayogi(entry.pos));
        add(PartOfSpeech::Conjunction, pos::is_conjunction(entry.pos));
        add(PartOfSpeech::Indeclinable, pos::is_avyaya(entry.pos));
    }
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
}

/// A possible interpretation. No reading implies a correction or a unique role.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reading<'a> {
    pub lemma: &'static str,
    pub part: PartOfSpeech,
    /// Exact nominal ending from the input, if this reading used a split.
    pub suffix: Option<&'a str>,
    pub features: Features,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Case;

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
        assert!(readings("झझझझझझमा").is_empty());
        assert!(readings("किताबहरूहरूमा").is_empty());
        assert!(readings("पठाउनुहरू").is_empty());
        assert!(readings(&"क".repeat(4400)).is_empty());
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
