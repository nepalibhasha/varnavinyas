//! Keep a word-final halanta visible before an attached विभक्ति or `हरू`.
//!
//! `संसद्` + `मा` is written with U+200C (ZWNJ) between the parts so the final
//! consonant does not fuse with the ending. The Academy sources require the
//! halanta (3(ङ)) and the joined ending (3(घ)) but do not mention ZWNJ, so a
//! missing joiner is an optional `Variant`, never an error.

use varnavinyas_kosha::{Kosha, kosha};
use varnavinyas_prakriya::{DiagnosticKind, Rule};

use super::arbitration::overlaps_existing_span;
use super::ra_ya_joiner;
use crate::diagnostic::{Diagnostic, DiagnosticCategory, DiagnosticEvidence};
use crate::tokenizer::AnalyzedToken;

pub(super) const ZWNJ: char = '\u{200c}';
pub(super) const ZWJ: char = '\u{200d}';
pub(super) const HALANTA: char = '्';
const RULE_CODE: &str = "3(ङ)-विभक्ति-ZWNJ";
const EXPLANATION: &str = "हलन्त शब्दमा विभक्ति वा हरू जोड्दा अन्तिम वर्णको रूप जोगाउन बीचमा शून्य-चौडाइ अयोजक (ZWNJ, U+200C) राखिन्छ";
pub(super) const ENDINGS: &[&str] = &[
    "हरू",
    "द्वारा",
    "देखि",
    "लाई",
    "बाट",
    "ले",
    "को",
    "का",
    "की",
    "मा",
];

/// Return the ZWNJ spelling of `word`, or `None` when the rule does not apply
/// or `word` is already written that way.
fn joined_form(word: &str) -> Option<String> {
    if !word.contains(HALANTA) {
        return None;
    }
    let lex = kosha();
    let mut stem = word;
    while let Some(shorter) = ENDINGS.iter().find_map(|ending| stem.strip_suffix(ending)) {
        let main = shorter.trim_end_matches([ZWNJ, ZWJ]);
        if main.ends_with(HALANTA) {
            // A whole dictionary word (तत्मा, हल्का) owns its conjunct.
            if !is_nominal_headword(main, lex) || lex.lookup(word).is_some() {
                return None;
            }
            let joined = format!("{main}{ZWNJ}{}", &word[shorter.len()..]);
            return (joined != word).then_some(joined);
        }
        stem = shorter;
    }
    None
}

/// Monosyllables (फट्, हल्, सन्) are excluded: they collide with ordinary
/// words such as फट्का and हल्का far more often than they take a विभक्ति.
fn is_nominal_headword(word: &str, lex: &Kosha) -> bool {
    varnavinyas_akshar::split_aksharas(word.trim_end_matches(HALANTA)).len() >= 3
        && lex.lookup(word).is_some_and(|entry| {
            ["नाम", "विशेषण", "सर्वनाम"]
                .iter()
                .any(|pos| entry.pos.starts_with(pos))
        })
}

pub(super) fn check_word_joiner(word: &str) -> Option<Diagnostic> {
    let (correction, rule_code, explanation) = if let Some(joined) = joined_form(word) {
        let correction = ra_ya_joiner::supported_spelling(&joined).unwrap_or(joined);
        (correction, RULE_CODE, EXPLANATION)
    } else {
        let correction = ra_ya_joiner::supported_spelling(word)?;
        let explanation = if correction.matches(ZWJ).count() > word.matches(ZWJ).count() {
            ra_ya_joiner::ADD_EXPLANATION
        } else {
            ra_ya_joiner::REMOVE_EXPLANATION
        };
        (correction, ra_ya_joiner::RULE_CODE, explanation)
    };
    Some(Diagnostic {
        evidence: DiagnosticEvidence::Generalized,
        span: (0, word.len()),
        incorrect: word.to_string(),
        correction,
        rule: Rule::VarnaVinyasNiyam(rule_code),
        explanation: explanation.to_string(),
        category: DiagnosticCategory::Halanta,
        kind: DiagnosticKind::Variant,
        confidence: 0.72,
        alternate_reasons: Vec::new(),
    })
}

/// Tokens already covered by another correction are skipped; that correction
/// receives the joiner through `apply_joiner_to_correction`.
pub(super) fn add_halanta_joiner_diagnostics(
    text: &str,
    tokens: &[AnalyzedToken],
    diagnostics: &mut Vec<Diagnostic>,
) {
    for token in tokens {
        let span = (token.start, token.end);
        if overlaps_existing_span(diagnostics, span) {
            continue;
        }
        if let Some(mut diagnostic) = check_word_joiner(token.source_text(text)) {
            diagnostic.span = span;
            diagnostics.push(diagnostic);
        }
    }
}

/// Never suggest a fused or unsupported form: rewrite each word of an existing correction.
pub(super) fn apply_joiner_to_correction(diagnostic: &mut Diagnostic) {
    if diagnostic.incorrect == diagnostic.correction {
        return;
    }
    add_joiners(&mut diagnostic.correction);
    for reason in &mut diagnostic.alternate_reasons {
        if let Some(correction) = &mut reason.correction {
            add_joiners(correction);
        }
    }
}

fn add_joiners(text: &mut String) {
    if !text.contains(HALANTA) {
        return;
    }
    let is_word_char =
        |c: char| matches!(c, '\u{0900}'..='\u{0963}' | '\u{0970}'..='\u{097f}' | ZWNJ | ZWJ);
    let mut output = String::with_capacity(text.len() + ZWNJ.len_utf8());
    let mut rest = text.as_str();
    while !rest.is_empty() {
        let word_len = rest.find(|c| !is_word_char(c)).unwrap_or(rest.len());
        let (word, tail) = rest.split_at(word_len);
        let joined = joined_form(word);
        let word = joined.as_deref().unwrap_or(word);
        match ra_ya_joiner::supported_spelling(word) {
            Some(spelling) => output.push_str(&spelling),
            None => output.push_str(word),
        }
        let gap_len = tail.find(is_word_char).unwrap_or(tail.len());
        output.push_str(&tail[..gap_len]);
        rest = &tail[gap_len..];
    }
    *text = output;
}
