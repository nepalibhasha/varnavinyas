//! Sentence evidence for one reviewed pair: टिकाउ (adjective, "durable") and
//! टिकाऊ (command, "make it last").
//!
//! PS (ञ) lists the adjective with a short final उ and PS (म) keeps a command's
//! final ऊ long, so a written टिकाऊ is either a correct command or a misspelled
//! adjective. Only bounded frames decide; every other sentence keeps the
//! word-level suggestion, which Fix All skips.
use super::{DiagnosticCategory, DiagnosticKind, Rule, SentenceSpan, horizontal_gap};
use crate::{Diagnostic, DiagnosticEvidence, tokenizer::AnalyzedToken};

pub(super) const COMMAND: &str = "टिकाऊ";
pub(super) const ADJECTIVE: &str = "टिकाउ";

/// Forms that link a subject to an adjective and cannot follow a command
/// inside its own clause.
const COPULAS: &[&str] = &[
    "छ",
    "छन्",
    "छैन",
    "छैनन्",
    "थियो",
    "थिए",
    "थिएन",
    "थिएनन्",
    "हुन्छ",
    "हुन्छन्",
    "हुँदैन",
    "हुँदैनन्",
    "हो",
    "होइन",
    "हुन्",
    "होइनन्",
];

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
pub(super) fn reading(
    text: &str,
    tokens: &[AnalyzedToken],
    sentence: SentenceSpan,
    idx: usize,
) -> Option<Reading> {
    // Both frames need a word directly before टिकाऊ. A quotation mark, comma
    // or line break in between means the evidence is not from this clause.
    let previous = previous_in_clause(text, tokens, sentence, idx)?;
    let previous_surface = tokens[previous].surface();
    if NAME_CUES.contains(&previous_surface.as_ref()) {
        return None;
    }

    // [subject] टिकाऊ छ।
    let copula = idx + 1;
    if copula < sentence.end_token
        && horizontal_gap(text, &tokens[idx], &tokens[copula])
        && COPULAS.contains(&tokens[copula].surface().as_ref())
        && clause_end(text, tokens, copula).is_some()
        && !is_object(&previous_surface)
    {
        return Some(Reading::Adjective);
    }

    // [object]लाई टिकाऊ।  /  पाँच वर्ष टिकाऊ।  /  [object]लाई पाँच वर्ष टिकाऊ।
    // A question is not a command.
    if clause_end(text, tokens, idx).is_some_and(|mark| mark != Some('?'))
        && (is_object(&previous_surface) || is_duration(text, tokens, sentence, previous))
    {
        return Some(Reading::Command);
    }
    None
}

fn previous_in_clause(
    text: &str,
    tokens: &[AnalyzedToken],
    sentence: SentenceSpan,
    idx: usize,
) -> Option<usize> {
    let previous = idx.checked_sub(1)?;
    (previous >= sentence.start_token && horizontal_gap(text, &tokens[previous], &tokens[idx]))
        .then_some(previous)
}

fn is_object(surface: &str) -> bool {
    surface
        .strip_suffix("लाई")
        .is_some_and(|stem| !stem.is_empty())
}

fn is_duration(text: &str, tokens: &[AnalyzedToken], sentence: SentenceSpan, unit: usize) -> bool {
    DURATION_UNITS.contains(&tokens[unit].surface().as_ref())
        && previous_in_clause(text, tokens, sentence, unit).is_some_and(|quantity| {
            let quantity = tokens[quantity].surface();
            QUANTITIES.contains(&quantity.as_ref()) || quantity.chars().all(char::is_numeric)
        })
}

/// Whether the clause ends right after token `idx`, and with which mark.
/// `Some(None)` is the end of the text or line; `None` means it continues.
fn clause_end(text: &str, tokens: &[AnalyzedToken], idx: usize) -> Option<Option<char>> {
    let rest_end = tokens.get(idx + 1).map_or(text.len(), |next| next.start);
    let gap = &text[tokens[idx].end..rest_end];
    match gap.chars().find(|ch| !ch.is_whitespace() || *ch == '\n') {
        None if idx + 1 == tokens.len() => Some(None),
        Some('\n') => Some(None),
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
