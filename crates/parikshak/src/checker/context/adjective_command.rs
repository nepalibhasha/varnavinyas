//! Sentence evidence for one reviewed pair: टिकाउ (adjective, "durable") and
//! टिकाऊ (command, "make it last").
//!
//! PS (ञ) lists the adjective with a short final उ and PS (म) keeps a command's
//! final ऊ long, so a written टिकाऊ is either a correct command or a misspelled
//! adjective. Only bounded frames decide; every other sentence keeps the
//! word-level suggestion, which Fix All skips.
use std::borrow::Cow;

use varnavinyas_akshar::orthographic_lookup_form;
use varnavinyas_vyakaran::{
    sentence::{PartOfSpeech, Reading as TokenReading},
    verb_evidence::VerbForm,
};

use super::{ContextSentence, DiagnosticCategory, DiagnosticKind, Rule, horizontal_gap};
use crate::{Diagnostic, DiagnosticEvidence};

pub(super) const COMMAND: &str = "टिकाऊ";
pub(super) const ADJECTIVE: &str = "टिकाउ";

/// A word here introduces a name, which keeps the writer's spelling.
const NAME_CUES: &[&str] = &["नाम", "नामक", "श्री", "श्रीमती", "सुश्री"];

const QUANTITIES: &[&str] = &[
    "एक",
    "दुई",
    "तीन",
    "चार",
    "पाँच",
    "छ",
    "सात",
    "आठ",
    "नौ",
    "दस",
    "केही",
    "धेरै",
];
const DURATION_UNITS: &[&str] = &["घण्टा", "दिन", "हप्ता", "महिना", "वर्ष"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Reading {
    Adjective,
    Command,
}

/// The reading that the clause around token `idx` supports, if any.
pub(super) fn reading(text: &str, sentence: &ContextSentence<'_>, idx: usize) -> Option<Reading> {
    // Both frames need a word directly before टिकाऊ. A quotation mark, comma
    // or line break in between means the evidence is not from this clause.
    let previous = previous_in_clause(sentence, idx)?;
    let previous_word = word(sentence, previous)?;
    if NAME_CUES.contains(&previous_word.as_ref()) {
        return None;
    }

    let previous_readings = sentence.token(previous)?.readings();
    let object = previous_readings.iter().any(TokenReading::is_object_marked);

    // [subject] टिकाऊ छ। A copula cannot follow a command in its own clause.
    // A word in लाई that nothing explains may still be an object, so missing
    // evidence does not count for the adjective.
    let copula = idx + 1;
    if horizontal_gap(sentence, idx)
        && clause_end(text, sentence, copula).is_some()
        && has_reading(sentence, copula, |r| r.part == PartOfSpeech::Copula)
        && !object
        && !(previous_readings.is_empty() && previous_word.ends_with("लाई"))
    {
        return Some(Reading::Adjective);
    }

    // [object]लाई टिकाऊ।  /  पाँच वर्ष टिकाऊ।  /  [object]लाई पाँच वर्ष टिकाऊ।
    // A question is not a command.
    if clause_end(text, sentence, idx).is_some_and(|mark| mark != Some('?'))
        && (object || is_duration(sentence, previous))
        && has_reading(sentence, idx, |r| r.verb_form == Some(VerbForm::Imperative))
    {
        return Some(Reading::Command);
    }
    None
}

/// Whether some reading of the token matches. Other readings may compete.
fn has_reading(
    sentence: &ContextSentence<'_>,
    idx: usize,
    matches: impl Fn(&TokenReading<'_>) -> bool,
) -> bool {
    sentence
        .token(idx)
        .is_some_and(|token| token.readings().iter().any(matches))
}

/// The word without ZWNJ/ZWJ, which do not change what it is evidence for.
fn word<'a>(sentence: &ContextSentence<'a>, idx: usize) -> Option<Cow<'a, str>> {
    Some(orthographic_lookup_form(sentence.token(idx)?.text()))
}

fn previous_in_clause(sentence: &ContextSentence<'_>, idx: usize) -> Option<usize> {
    idx.checked_sub(1)
        .filter(|&previous| horizontal_gap(sentence, previous))
}

fn is_duration(sentence: &ContextSentence<'_>, unit: usize) -> bool {
    word(sentence, unit).is_some_and(|unit| DURATION_UNITS.contains(&unit.as_ref()))
        && previous_in_clause(sentence, unit)
            .and_then(|quantity| word(sentence, quantity))
            .is_some_and(|quantity| {
                QUANTITIES.contains(&quantity.as_ref()) || quantity.chars().all(char::is_numeric)
            })
}

/// Whether the clause ends right after token `idx`, and with which mark.
/// `Some(None)` is the end of the text or line; `None` means it continues.
/// The mark can lie outside the sentence view, so read it from the document.
fn clause_end(text: &str, sentence: &ContextSentence<'_>, idx: usize) -> Option<Option<char>> {
    let (_, end) = sentence.token(idx)?.byte_span();
    match text[end..]
        .chars()
        .find(|ch| !ch.is_whitespace() || *ch == '\n')
    {
        None | Some('\n') => Some(None),
        Some(mark @ ('।' | '.' | '!' | '?' | ',' | ';')) => Some(Some(mark)),
        _ => None,
    }
}

pub(super) fn adjective_diagnostic(text: &str, span: (usize, usize)) -> Diagnostic {
    Diagnostic {
        evidence: DiagnosticEvidence::CuratedInventory,
        span,
        incorrect: text[span.0..span.1].to_owned(),
        correction: ADJECTIVE.to_owned(),
        rule: Rule::VarnaVinyasNiyam("PS-Saisanik-ह्रस्वदीर्घ-(ञ)-context-विशेषण"),
        explanation: format!(
            "शैक्षणिक व्याकरण (ञ): यहाँ विशेषण भएकाले '{ADJECTIVE}' लेखिन्छ; आज्ञार्थक क्रियामा '{COMMAND}' मान्य छ"
        ),
        category: DiagnosticCategory::HrasvaDirgha,
        kind: DiagnosticKind::Error,
        confidence: 0.90,
        alternate_reasons: Vec::new(),
    }
}
