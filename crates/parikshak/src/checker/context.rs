use std::collections::HashSet;

use varnavinyas_kosha::kosha;
use varnavinyas_prakriya::{DiagnosticKind, Rule};
use varnavinyas_vyakaran::sentence::{Sentence, TokenSpan};

use crate::diagnostic::{Diagnostic, DiagnosticCategory};
use crate::tokenizer::AnalyzedToken;

use super::arbitration::{PassCollector, overlaps_existing_span};

mod adjective_command;
mod converb;

type ContextSentence<'a> = Sentence<'a, AnalyzedToken>;

impl TokenSpan for AnalyzedToken {
    fn byte_span(&self) -> (usize, usize) {
        self.span()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ContextRoleHint {
    FinalPredicate,
    Converb,
}

impl ContextRoleHint {
    fn rank(self) -> u8 {
        match self {
            Self::FinalPredicate => 1,
            Self::Converb => 1,
        }
    }
}

#[derive(Debug, Clone)]
struct ContextCandidate {
    span: (usize, usize),
    incorrect: String,
    correction: String,
    rule: Rule,
    explanation: String,
    category: DiagnosticCategory,
    kind: DiagnosticKind,
    confidence: f32,
    role_hint: ContextRoleHint,
    evidence: crate::DiagnosticEvidence,
}

impl From<ContextCandidate> for Diagnostic {
    fn from(candidate: ContextCandidate) -> Self {
        Diagnostic {
            evidence: candidate.evidence,
            span: candidate.span,
            incorrect: candidate.incorrect,
            correction: candidate.correction,
            rule: candidate.rule,
            explanation: candidate.explanation,
            category: candidate.category,
            kind: candidate.kind,
            confidence: candidate.confidence,
            alternate_reasons: Vec::new(),
        }
    }
}

pub(crate) fn add_context_diagnostics(
    text: &str,
    tokens: &[AnalyzedToken],
    blocked_spans: &mut HashSet<(usize, usize)>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for sentence in sentences(text, tokens) {
        let mut candidates = sentence_context_candidates(&sentence);
        candidates.sort_by(|a, b| {
            b.confidence
                .total_cmp(&a.confidence)
                .then_with(|| b.role_hint.rank().cmp(&a.role_hint.rank()))
                .then_with(|| b.span.1.cmp(&a.span.1))
                .then_with(|| a.span.0.cmp(&b.span.0))
        });

        for candidate in candidates {
            let span = candidate.span;
            if blocked_spans.contains(&span) || overlaps_existing_span(diagnostics, span) {
                continue;
            }

            let kind = candidate.kind;
            diagnostics.push(candidate.into());
            if !matches!(kind, DiagnosticKind::Ambiguous) {
                blocked_spans.insert(span);
            }
        }
    }
}

/// Settle word-level suggestions whose competing readings the sentence can tell
/// apart. A supported command withdraws the suggestion, a supported adjective
/// replaces it with an `Error`, and anything else leaves it as it was.
pub(crate) fn resolve_competing_readings(
    text: &str,
    tokens: &[AnalyzedToken],
    blocked_spans: &mut HashSet<(usize, usize)>,
    collector: &mut PassCollector,
) {
    use adjective_command::{ADJECTIVE, COMMAND, Reading, adjective_diagnostic, reading};

    if !text.contains(COMMAND) {
        return;
    }
    for sentence in sentences(text, tokens) {
        for idx in 0..sentence.token_count() {
            let Some(token) = sentence.token(idx).filter(|t| t.text() == COMMAND) else {
                continue;
            };
            let span = token.byte_span();
            let replacement = match reading(text, &sentence, idx) {
                Some(Reading::Adjective) => Some(adjective_diagnostic(text, span)),
                Some(Reading::Command) => None,
                None => continue,
            };
            let promoted = replacement.is_some();
            if collector.settle_ambiguous(span, ADJECTIVE, replacement) && promoted {
                blocked_spans.insert(span);
            }
        }
    }
}

/// Every source character between two tokens must be horizontal whitespace:
/// clauses, quotations, sense numbers and line breaks must never supply
/// evidence for a neighboring construction.
fn horizontal_gap(sentence: &ContextSentence<'_>, left: usize) -> bool {
    let Some(gap) = sentence.gap_after(left) else {
        return false;
    };
    !gap.is_empty()
        && gap.chars().all(|ch| {
            matches!(
                ch,
                ' ' | '\t' | '\u{a0}' | '\u{1680}' | '\u{2000}'
                    ..='\u{200a}' | '\u{202f}' | '\u{205f}' | '\u{3000}'
            )
        })
}

fn sentences<'a>(
    text: &'a str,
    tokens: &'a [AnalyzedToken],
) -> impl Iterator<Item = ContextSentence<'a>> {
    tokens
        .chunk_by(|left, right| {
            !text[left.end..right.start]
                .chars()
                .any(is_sentence_terminal_char)
        })
        .map(|sentence| Sentence::new(text, sentence))
}

fn is_sentence_terminal_char(ch: char) -> bool {
    matches!(ch, '।' | '.' | '!' | '?' | '؟')
}

fn sentence_context_candidates(sentence: &ContextSentence<'_>) -> Vec<ContextCandidate> {
    let mut out = converb::candidates(sentence);
    if let Some(candidate) = final_hos_candidate(sentence) {
        out.push(candidate);
    }
    out
}

fn final_hos_candidate(sentence: &ContextSentence<'_>) -> Option<ContextCandidate> {
    let last_idx = sentence.token_count().checked_sub(1)?;
    let last = sentence.token(last_idx)?;
    if last.text() != "होस" {
        return None;
    }

    let prev = sentence.token(last_idx.checked_sub(1)?)?;
    let phrase = format!("{} होस्", prev.text());
    let lex = kosha();
    let (confidence, explanation) = if lex.contains(&phrase) || lex.lookup(&phrase).is_some() {
        (0.97, "वाक्यको अन्त्यमा कामना/आशीर्वादसूचक प्रयोगमा 'होस्' लेखिन्छ")
    } else if looks_like_final_predicate_context(prev.text()) {
        (
            0.89,
            "वाक्यको अन्त्यमा कामना/काम्य अर्थ दिने क्रियापदमा 'होस्' लेखिन्छ",
        )
    } else {
        return None;
    };

    Some(ContextCandidate {
        span: last.byte_span(),
        incorrect: last.text().to_string(),
        correction: "होस्".to_string(),
        rule: Rule::VarnaVinyasNiyam("3(ङ)-context-होस्"),
        explanation: explanation.to_string(),
        kind: DiagnosticKind::Error,
        category: DiagnosticCategory::Halanta,
        confidence,
        role_hint: ContextRoleHint::FinalPredicate,
        evidence: crate::DiagnosticEvidence::CuratedInventory,
    })
}

fn looks_like_final_predicate_context(prev_surface: &str) -> bool {
    if looks_like_case_marked_or_possessive(prev_surface) {
        return false;
    }
    if looks_like_finite_verb(prev_surface) {
        return false;
    }
    true
}

fn looks_like_case_marked_or_possessive(surface: &str) -> bool {
    surface.ends_with("को")
        || surface.ends_with("का")
        || surface.ends_with("की")
        || matches!(
            surface,
            "मेरो"
                | "तेरो"
                | "उसको"
                | "उनको"
                | "हाम्रो"
                | "तिम्रो"
                | "तपाईंको"
                | "आफ्नो"
                | "यिनको"
                | "तिनको"
        )
}

fn looks_like_finite_verb(surface: &str) -> bool {
    surface.ends_with("छ")
        || surface.ends_with("छन्")
        || surface.ends_with("छु")
        || surface.ends_with("छौ")
        || surface.ends_with("थियो")
        || surface.ends_with("गयो")
        || surface.ends_with("आयो")
        || surface.ends_with("भयो")
        || surface.ends_with("गर्यो")
        || surface.ends_with("गर्छ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tokenizer::tokenize_analyzed;

    #[test]
    fn sentence_spans_split_on_terminal_punctuation() {
        let text = "नेपाल राम्रो हो। यहाँ शान्ति होस";
        let tokens = tokenize_analyzed(text);

        let mut sentences = sentences(text, &tokens);
        let first = sentences.next().unwrap();
        let second = sentences.next().unwrap();
        assert_eq!(first.token_count(), 3);
        assert_eq!(second.token_count(), 3);
        assert_eq!(first.byte_span(), Some((0, text.find('।').unwrap())));
        assert_eq!(
            second.byte_span(),
            Some((text.find("यहाँ").unwrap(), text.len()))
        );
        assert!(first.token(3).is_none());
        assert!(first.gap_after(2).is_none());
        assert!(sentences.next().is_none());
    }

    #[test]
    fn borrowed_tokens_keep_document_offsets_and_joiners() {
        let text = "🙂 राम। संसद्‌मा\tविद्वान्‍हरू।";
        let tokens = tokenize_analyzed(text);
        let second = sentences(text, &tokens).nth(1).unwrap();
        assert_eq!(second.token_count(), 2);
        assert_eq!(second.gap_after(0), Some("\t"));
        for (index, word) in ["संसद्‌मा", "विद्वान्‍हरू"].into_iter().enumerate()
        {
            let token = second.token(index).unwrap();
            let (start, end) = token.byte_span();
            assert_eq!(start, text.find(word).unwrap());
            assert_eq!(token.text(), word);
            assert_eq!(token.text().as_ptr(), text[start..end].as_ptr());
        }
        let readings = second.token(0).unwrap().readings();
        assert!(
            readings
                .iter()
                .any(|r| r.lemma == "संसद्" && r.suffix == Some("मा"))
        );
    }

    #[test]
    fn overlapping_stem_and_suffix_do_not_change_context_text() {
        // A guessed split can count the same म in both the stem and the suffix.
        let text = "रामा";
        let tokens = [AnalyzedToken {
            stem: "राम".into(),
            suffix: Some("मा".into()),
            start: 0,
            end: text.len(),
        }];
        assert_ne!(tokens[0].surface(), text);
        let sentence = sentences(text, &tokens).next().unwrap();
        assert_eq!(sentence.token(0).unwrap().text(), text);
    }

    #[test]
    fn structural_final_hos_rejects_possessive_nominal_context() {
        let text = "उसको होस";
        let tokens = tokenize_analyzed(text);
        let sentence = sentences(text, &tokens).next().unwrap();
        assert!(final_hos_candidate(&sentence).is_none());
    }
}
