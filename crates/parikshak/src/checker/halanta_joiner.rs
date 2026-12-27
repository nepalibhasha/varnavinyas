//! Optional typography: keep a word-final halanta visible before an attached
//! `हरू` or विभक्ति by suggesting ZWNJ (`संसद्मा` -> `संसद्‌मा`).
//!
//! The Academy sources require the halanta and the attached ending but do not
//! ask for ZWNJ. The suggestion therefore belongs to the opt-in style pass and
//! never changes other corrections or a joiner the writer already typed.

use varnavinyas_kosha::{
    Kosha, kosha,
    part_of_speech::{is_adjective, is_noun, is_pronoun},
};
use varnavinyas_prakriya::{DiagnosticKind, Rule};

use super::arbitration::overlaps_existing_span;
use crate::diagnostic::{Diagnostic, DiagnosticCategory, DiagnosticEvidence};
use crate::tokenizer::AnalyzedToken;

const RULE_CODE: &str = "typography-halanta-zwnj";
const EXPLANATION: &str = "वैकल्पिक टाइपोग्राफी सुझाव: हलन्त शब्दमा हरू वा विभक्ति जोड्दा अन्तिम वर्णको रूप जोगाउन बीचमा शून्य-चौडाइ अयोजक (ZWNJ, U+200C) राख्न सकिन्छ";
const PLURAL: &str = "हरू";
const CASE_ENDINGS: &[&str] = &["ले", "लाई", "बाट", "द्वारा", "देखि", "को", "का", "की", "मा"];
const MAX_TOKEN_CHARS: usize = 128;

/// Runs after the phrase suggestions. The token is not marked as blocked, so
/// the informational grammar notes for it are still reported.
pub(super) fn add_halanta_joiner_suggestions(
    text: &str,
    tokens: &[AnalyzedToken],
    diagnostics: &mut Vec<Diagnostic>,
) {
    let lex = kosha();
    for token in tokens {
        let span = (token.start, token.end);
        let word = token.source_text(text);
        let Some(stem) = halanta_stem(word) else {
            continue;
        };
        if word.chars().count() > MAX_TOKEN_CHARS
            || !is_joinable_headword(stem, lex)
            // A whole dictionary word (तत्मा) owns its conjunct.
            || lex.lookup(word).is_some()
            || overlaps_existing_span(diagnostics, span)
        {
            continue;
        }
        diagnostics.push(Diagnostic {
            evidence: DiagnosticEvidence::Generalized,
            span,
            incorrect: word.to_string(),
            correction: format!("{stem}\u{200c}{}", &word[stem.len()..]),
            rule: Rule::Vyakaran(RULE_CODE),
            explanation: EXPLANATION.to_string(),
            category: DiagnosticCategory::Halanta,
            kind: DiagnosticKind::Variant,
            confidence: 0.7,
            alternate_reasons: Vec::new(),
        });
    }
}

/// Strip `हरू`, one case ending, or both. `None` unless something was removed
/// and the rest ends in a halanta.
fn halanta_stem(word: &str) -> Option<&str> {
    let without_case = CASE_ENDINGS
        .iter()
        .find_map(|ending| word.strip_suffix(ending))
        .unwrap_or(word);
    let stem = without_case.strip_suffix(PLURAL).unwrap_or(without_case);
    (stem.len() < word.len() && stem.ends_with('्')).then_some(stem)
}

/// Monosyllables (फट्, हल्, सन्) are excluded: they collide with ordinary
/// words such as फट्का far more often than they take an ending.
fn is_joinable_headword(stem: &str, lex: &Kosha) -> bool {
    varnavinyas_akshar::split_aksharas(stem.trim_end_matches('्')).len() >= 3
        && lex.lookup(stem).is_some_and(|entry| {
            is_noun(entry.pos) || is_adjective(entry.pos) || is_pronoun(entry.pos)
        })
}
