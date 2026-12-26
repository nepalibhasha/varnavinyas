use std::collections::HashSet;

use varnavinyas_prakriya::{DiagnosticKind, Rule};

use crate::diagnostic::{Diagnostic, DiagnosticCategory};
use crate::tokenizer::AnalyzedToken;

/// Optional grammar-pass heuristics (morphological ambiguity and reviewed samasa notes).
///
/// Clause-sensitive suffix heuristics (`ergative-le-intransitive`,
/// `genitive-mismatch-plural`, and `quantifier-plural-redundancy`) were retired
/// because local token-window confidence is too low without sentence/clause parsing.
pub(crate) fn add_grammar_diagnostics(
    tokens: &[AnalyzedToken],
    blocked_spans: &HashSet<(usize, usize)>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    use varnavinyas_vyakaran::MorphAnalyzer;

    let analyzer = varnavinyas_vyakaran::RuleBasedAnalyzer;

    for token in tokens {
        let span = (token.start, token.end);
        if blocked_spans.contains(&span) || token.stem.chars().count() > 128 {
            continue;
        }

        let full = token.surface().into_owned();

        if let Ok(analyses) = analyzer.analyze(&full) {
            if analyses.len() > 1 {
                diagnostics.push(Diagnostic {
                    evidence: crate::DiagnosticEvidence::Heuristic,
                    span,
                    incorrect: full.clone(),
                    correction: full.clone(),
                    rule: Rule::Vyakaran("morph-ambiguity"),
                    explanation: "व्याकरण विश्लेषण अस्पष्ट: एकभन्दा बढी सम्भावित संरचना".to_string(),
                    category: DiagnosticCategory::ShuddhaTable,
                    kind: DiagnosticKind::Ambiguous,
                    confidence: 0.55,
                    alternate_reasons: Vec::new(),
                });
            }
        }

        // Outer case/particle suffixes are not compound members. Respect the
        // conservative stem already established by the shared affix analyzer.
        let candidates = varnavinyas_samasa::analyze_compound(&token.stem);
        if let Some(top) = candidates.first() {
            if top.score >= 0.75 {
                let mut composition = format!("{} + {}", top.left, top.right);
                let mut explanation =
                    format!("समास सम्भावना ({:?}): {}", top.samasa_type, top.vigraha);
                if let Some(suffix) = &token.suffix {
                    composition.push_str(&format!(" + {suffix}"));
                    explanation.push_str(&format!("; बाहिरी प्रत्यय/निपात: {suffix}"));
                }
                push_best_grammar_variant(
                    diagnostics,
                    Diagnostic {
                        evidence: crate::DiagnosticEvidence::Heuristic,
                        span,
                        incorrect: full.clone(),
                        correction: composition,
                        rule: Rule::Vyakaran("samasa-heuristic"),
                        explanation,
                        category: DiagnosticCategory::Sandhi,
                        kind: DiagnosticKind::Variant,
                        confidence: top.score.min(0.9),
                        alternate_reasons: Vec::new(),
                    },
                );
            }
        }
    }
}

fn push_best_grammar_variant(diagnostics: &mut Vec<Diagnostic>, candidate: Diagnostic) {
    let existing = diagnostics.iter_mut().find(|d| {
        d.span == candidate.span
            && matches!(d.kind, DiagnosticKind::Variant)
            && matches!(d.rule, Rule::Vyakaran(_))
    });

    if let Some(diag) = existing {
        if candidate.confidence > diag.confidence {
            *diag = candidate;
        }
    } else {
        diagnostics.push(candidate);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_variant(span: (usize, usize), rule_code: &'static str, confidence: f32) -> Diagnostic {
        Diagnostic {
            evidence: crate::DiagnosticEvidence::Heuristic,
            span,
            incorrect: "x".to_string(),
            correction: "y".to_string(),
            rule: Rule::Vyakaran(rule_code),
            explanation: "heuristic".to_string(),
            category: DiagnosticCategory::ShuddhaTable,
            kind: DiagnosticKind::Variant,
            confidence,
            alternate_reasons: Vec::new(),
        }
    }

    #[test]
    fn keeps_highest_confidence_variant_per_span() {
        let mut diagnostics = Vec::new();

        push_best_grammar_variant(
            &mut diagnostics,
            mk_variant((3, 12), "section4-phrase-style", 0.78),
        );
        push_best_grammar_variant(
            &mut diagnostics,
            mk_variant((3, 12), "samasa-heuristic", 0.86),
        );

        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].rule, Rule::Vyakaran("samasa-heuristic"));
        assert_eq!(diagnostics[0].confidence, 0.86);
    }

    #[test]
    fn keeps_variants_for_different_spans() {
        let mut diagnostics = Vec::new();

        push_best_grammar_variant(
            &mut diagnostics,
            mk_variant((0, 6), "section4-phrase-style", 0.78),
        );
        push_best_grammar_variant(
            &mut diagnostics,
            mk_variant((7, 14), "samasa-heuristic", 0.86),
        );

        assert_eq!(diagnostics.len(), 2);
    }
}
