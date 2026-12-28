//! Possible grammatical readings for the words of one sentence.
//!
//! This module gathers evidence and never picks a winner. A word keeps every
//! reading the lexicon and the reviewed ending tables support, and a word
//! without evidence has no readings. Callers decide what a combination of
//! readings means for spelling.
//!
//! Tokenization belongs to the caller: tokens borrow their text and carry byte
//! spans into the original source.
use std::borrow::Cow;

use varnavinyas_kosha::{kosha, part_of_speech};

use crate::verb_evidence::{self, VerbForm};
use crate::{CASE_SUFFIXES, Case, Features, Number, PLURAL_SUFFIXES, Person, Tense};

/// A word as the writer typed it, with its byte span in the source text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SentenceToken<'a> {
    pub text: &'a str,
    pub span: (usize, usize),
}

/// Part of speech that a reading assigns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WordClass {
    Noun,
    Pronoun,
    Adjective,
    Adverb,
    /// नामयोगी
    Postposition,
    Verb,
    /// Finite forms of हुनु that link a subject to its complement.
    Copula,
}

/// How a reading is supported.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Support {
    /// The lemma is a dictionary headword of this class, or the form is in a
    /// reviewed table.
    Attested,
    /// Only the ending is recognized. Names and other words missing from the
    /// dictionary get this, as in दीपेशलाई.
    EndingOnly,
}

/// One possible reading of a word.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reading<'a> {
    pub class: WordClass,
    pub lemma: Cow<'a, str>,
    pub verb_form: Option<VerbForm>,
    pub features: Features,
    pub support: Support,
}

impl<'a> Reading<'a> {
    fn new(class: WordClass, lemma: impl Into<Cow<'a, str>>) -> Self {
        Self {
            class,
            lemma: lemma.into(),
            verb_form: None,
            features: Features::default(),
            support: Support::Attested,
        }
    }

    /// Whether the word carries लाई, which marks direct and indirect objects.
    /// The case table labels both uses `Dative`.
    pub fn is_object_marked(&self) -> bool {
        matches!(self.features.case, Some(Case::Dative | Case::Accusative))
    }
}

/// A token and every reading supported for it. No readings means unknown.
#[derive(Debug, Clone)]
pub struct TokenReadings<'a> {
    pub token: SentenceToken<'a>,
    pub readings: Vec<Reading<'a>>,
}

impl TokenReadings<'_> {
    pub fn is_unknown(&self) -> bool {
        self.readings.is_empty()
    }

    /// Whether some reading has this class. Other readings may compete with it.
    pub fn may_be(&self, class: WordClass) -> bool {
        self.readings.iter().any(|reading| reading.class == class)
    }

    /// Whether some reading is this verb form. Other readings may compete.
    pub fn may_be_verb_form(&self, form: VerbForm) -> bool {
        self.readings
            .iter()
            .any(|reading| reading.verb_form == Some(form))
    }

    /// Whether some reading marks an object. Other readings may compete.
    pub fn may_be_object(&self) -> bool {
        self.readings.iter().any(Reading::is_object_marked)
    }
}

/// The words of one sentence, in source order.
#[derive(Debug, Clone)]
pub struct SentenceReadings<'a> {
    pub tokens: Vec<TokenReadings<'a>>,
}

impl<'a> SentenceReadings<'a> {
    /// Collect readings for tokens the caller has already limited to one
    /// sentence. Words are read independently, so nothing here crosses a clause.
    pub fn new(tokens: impl IntoIterator<Item = SentenceToken<'a>>) -> Self {
        Self {
            tokens: tokens
                .into_iter()
                .map(|token| TokenReadings {
                    token,
                    readings: word_readings(token.text),
                })
                .collect(),
        }
    }

    /// Byte span from the first token to the last, or `None` without tokens.
    pub fn span(&self) -> Option<(usize, usize)> {
        Some((
            self.tokens.first()?.token.span.0,
            self.tokens.last()?.token.span.1,
        ))
    }
}

/// Finite हुनु forms. The dictionary lists some with a misleading class
/// (थियो as a noun) and omits others, so they are named here.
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

/// Every supported reading of a single word. ZWNJ/ZWJ do not affect the result.
pub fn word_readings(word: &str) -> Vec<Reading<'_>> {
    let mut readings = Vec::new();

    if let Some(&(_, tense, number)) = COPULAS.iter().find(|(form, ..)| *form == word) {
        let mut reading = Reading::new(WordClass::Copula, "हुनु");
        reading.verb_form = Some(VerbForm::Finite);
        reading.features.tense = Some(tense);
        reading.features.number = Some(number);
        reading.features.person = Some(Person::Third);
        readings.push(reading);
    }

    push_headword_readings(word, &mut readings);
    push_case_readings(word, &mut readings);
    for (lemma, form) in verb_evidence::readings(word) {
        let mut reading = Reading::new(WordClass::Verb, lemma);
        reading.verb_form = Some(form);
        readings.push(reading);
    }
    readings
}

fn push_headword_readings<'a>(word: &'a str, readings: &mut Vec<Reading<'a>>) {
    let Some(entry) = kosha().lookup(word) else {
        return;
    };
    for (class, matches) in [
        (WordClass::Noun, part_of_speech::is_noun(entry.pos)),
        (WordClass::Pronoun, part_of_speech::is_pronoun(entry.pos)),
        (
            WordClass::Adjective,
            part_of_speech::is_adjective(entry.pos),
        ),
        (WordClass::Adverb, part_of_speech::is_adverb(entry.pos)),
        (
            WordClass::Postposition,
            part_of_speech::is_namayogi(entry.pos),
        ),
    ] {
        if matches {
            readings.push(Reading::new(class, word));
        }
    }
}

/// `[stem](हरू)[case]` and `[stem]हरू`, with one ending of each kind.
fn push_case_readings<'a>(word: &'a str, readings: &mut Vec<Reading<'a>>) {
    let endings = CASE_SUFFIXES
        .iter()
        .map(|&(suffix, case)| (suffix, Some(case)))
        .chain([("", None)]);
    for (suffix, case) in endings {
        let Some(base) = word.strip_suffix(suffix) else {
            continue;
        };
        let plural = PLURAL_SUFFIXES
            .iter()
            .find_map(|plural| base.strip_suffix(plural));
        if case.is_none() && plural.is_none() {
            continue;
        }
        let stem = plural.unwrap_or(base);
        let features = Features {
            case,
            number: plural.map(|_| Number::Plural),
            ..Features::default()
        };

        let whole_is_headword = kosha().lookup(word).is_some();
        let long_stem = varnavinyas_akshar::split_aksharas(stem).len() >= 2;
        let before = readings.len();
        if let Some(entry) = kosha().lookup(stem) {
            for (class, matches) in [
                // जुलाई is the month, not the rare noun जु plus लाई. Pronouns
                // are short by nature, so मलाई keeps its म reading.
                (
                    WordClass::Noun,
                    part_of_speech::is_noun(entry.pos) && (long_stem || !whole_is_headword),
                ),
                (WordClass::Pronoun, part_of_speech::is_pronoun(entry.pos)),
            ] {
                if matches {
                    readings.push(Reading {
                        features,
                        ..Reading::new(class, stem)
                    });
                }
            }
        }
        // A headword such as सलाई is not evidence of a stem स plus लाई.
        if readings.len() == before
            && long_stem
            && !whole_is_headword
            && kosha().lookup(stem).is_none()
        {
            readings.push(Reading {
                features,
                support: Support::EndingOnly,
                ..Reading::new(WordClass::Noun, stem)
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn token(text: &str) -> TokenReadings<'_> {
        TokenReadings {
            token: SentenceToken {
                text,
                span: (0, text.len()),
            },
            readings: word_readings(text),
        }
    }

    #[test]
    fn adjective_and_command_spellings_have_different_readings() {
        let adjective = token("टिकाउ");
        assert!(adjective.may_be(WordClass::Adjective));
        assert!(!adjective.may_be_verb_form(VerbForm::Imperative));

        let command = token("टिकाऊ");
        assert!(command.may_be_verb_form(VerbForm::Imperative));
        assert!(!command.may_be(WordClass::Adjective));
        assert_eq!(command.readings[0].lemma, "टिकाउनु");
    }

    #[test]
    fn competing_readings_are_all_kept() {
        // "cream", or the pronoun म with an object marker.
        let word = token("मलाई");
        assert!(
            word.readings
                .iter()
                .any(|r| r.class == WordClass::Noun && !r.is_object_marked())
        );
        assert!(
            word.readings
                .iter()
                .any(|r| r.class == WordClass::Pronoun && r.lemma == "म" && r.is_object_marked())
        );
    }

    #[test]
    fn case_and_number_come_from_an_attested_stem() {
        let word = token("सरकारहरूलाई");
        let [reading] = word.readings.as_slice() else {
            panic!("{word:?}");
        };
        assert_eq!(reading.lemma, "सरकार");
        assert_eq!(reading.class, WordClass::Noun);
        assert_eq!(reading.features.case, Some(Case::Dative));
        assert_eq!(reading.features.number, Some(Number::Plural));
        assert_eq!(reading.support, Support::Attested);
    }

    #[test]
    fn unlisted_names_report_weaker_support() {
        let word = token("दीपेशलाई");
        assert!(word.may_be_object());
        assert!(
            word.readings
                .iter()
                .all(|r| r.support == Support::EndingOnly)
        );
    }

    #[test]
    fn a_headword_that_only_looks_inflected_is_not_an_object() {
        for word in ["सलाई", "दियासलाई", "जुलाई"] {
            assert!(token(word).may_be(WordClass::Noun), "{word}");
            assert!(!token(word).may_be_object(), "{word}");
        }
    }

    #[test]
    fn copulas_do_not_depend_on_dictionary_labels() {
        for &(form, tense, _) in COPULAS {
            let word = token(form);
            assert!(word.may_be(WordClass::Copula), "{form}");
            assert_eq!(word.readings[0].features.tense, Some(tense));
        }
    }

    #[test]
    fn verb_readings_name_their_infinitive() {
        for (surface, lemma, form) in [
            ("पठायो", "पठाउनु", VerbForm::Finite),
            ("पठाएको", "पठाउनु", VerbForm::Participle),
            ("नपठाऊ", "पठाउनु", VerbForm::Imperative),
            ("खाऊ", "खानु", VerbForm::Imperative),
        ] {
            assert!(
                word_readings(surface)
                    .iter()
                    .any(|r| r.lemma == lemma && r.verb_form == Some(form)),
                "{surface}: {:?}",
                word_readings(surface)
            );
        }
    }

    #[test]
    fn words_without_evidence_are_unknown() {
        for word in ["", "कखगघङ", "abc", "।"] {
            assert!(token(word).is_unknown(), "{word:?}");
        }
    }

    #[test]
    fn sentences_borrow_source_text_and_keep_spans() {
        let source = "🙂 यो जुत्ता संसद्\u{200c}लाई।";
        let spans = ["यो", "जुत्ता", "संसद्\u{200c}लाई"].map(|word| {
            let start = source.find(word).unwrap();
            (start, start + word.len())
        });
        let sentence = SentenceReadings::new(spans.map(|span| SentenceToken {
            text: &source[span.0..span.1],
            span,
        }));

        assert_eq!(sentence.span(), Some((spans[0].0, spans[2].1)));
        for (readings, span) in sentence.tokens.iter().zip(spans) {
            assert_eq!(readings.token.span, span);
            assert_eq!(readings.token.text.as_ptr(), source[span.0..].as_ptr());
        }
        // The typed joiner stays in the lemma and does not hide the case.
        assert!(sentence.tokens[2].may_be_object());
        assert_eq!(sentence.tokens[2].readings[0].support, Support::Attested);
        assert!(SentenceReadings::new([]).span().is_none());
    }
}
