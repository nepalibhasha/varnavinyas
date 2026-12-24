use varnavinyas_lekhya::check_punctuation_with_abbreviations;
use varnavinyas_prakriya::{DiagnosticKind, Rule};

use crate::diagnostic::{Diagnostic, DiagnosticCategory};

pub(crate) fn punctuation_diagnostics_with_abbreviations(
    text: &str,
    abbreviations: &[(usize, usize)],
    kind: DiagnosticKind,
    confidence: f32,
) -> Vec<Diagnostic> {
    check_punctuation_with_abbreviations(text, abbreviations)
        .into_iter()
        .map(|lekhya_diag| Diagnostic {
            evidence: crate::DiagnosticEvidence::Exact,
            span: lekhya_diag.span,
            incorrect: lekhya_diag.found,
            correction: lekhya_diag.expected,
            rule: Rule::ChihnaNiyam("Section 5"),
            explanation: lekhya_diag.rule.to_string(),
            category: DiagnosticCategory::Punctuation,
            kind,
            confidence,
            alternate_reasons: Vec::new(),
        })
        .collect()
}
