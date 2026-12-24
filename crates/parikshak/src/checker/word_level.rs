use crate::tokenizer::is_supported_stem;
use varnavinyas_kosha::kosha;
use varnavinyas_prakriya::DiagnosticKind;
use varnavinyas_prakriya::{Rule, RuleHit, collect_rule_hits};

use crate::diagnostic::{
    Diagnostic, DiagnosticCategory, DiagnosticReason, choose_diagnostic_category,
};

fn is_numeric_token(word: &str) -> bool {
    let mut saw_digit = false;

    for ch in word.chars() {
        if ch.is_numeric() {
            saw_digit = true;
            continue;
        }

        if matches!(ch, ',' | '.' | '/' | '-' | ':' | '%' | '–' | '—') {
            continue;
        }

        return false;
    }

    saw_digit
}

fn lexically_supported(word: &str, lex: &varnavinyas_kosha::Kosha) -> bool {
    lex.lookup(word).is_some() || lex.contains(word)
}

fn has_known_compound_split(word: &str, lex: &varnavinyas_kosha::Kosha) -> bool {
    const MAX_COMPOUND_CHARS: usize = 64;
    let total_chars = word.chars().count();
    if !(4..=MAX_COMPOUND_CHARS).contains(&total_chars) {
        return false;
    }

    for (left_chars, (idx, _)) in word.char_indices().enumerate().skip(1) {
        let right_chars = total_chars - left_chars;
        if left_chars < 2 || right_chars < 2 {
            continue;
        }
        let left = &word[..idx];
        let right = &word[idx..];
        if lexically_supported(left, lex) && lexically_supported(right, lex) {
            return true;
        }
    }

    false
}

fn has_known_infinitive_candidate(stem: &str, lex: &varnavinyas_kosha::Kosha) -> bool {
    let mut buf = String::with_capacity(stem.len() + 9);
    buf.push_str(stem);

    if stem.ends_with('्') {
        buf.push_str("नु");
        if lexically_supported(&buf, lex) {
            return true;
        }
    } else {
        buf.push_str("नु");
        if lexically_supported(&buf, lex) {
            return true;
        }
        buf.truncate(stem.len());
        buf.push_str("्नु");
        if lexically_supported(&buf, lex) {
            return true;
        }
    }

    if stem.ends_with('ा') {
        for tail in ["उनु", "इनु"] {
            buf.truncate(stem.len());
            buf.push_str(tail);
            if lexically_supported(&buf, lex) {
                return true;
            }
        }
    }

    false
}

fn has_supported_productive_verb_form(word: &str, lex: &varnavinyas_kosha::Kosha) -> bool {
    for suffix in ["दै", "ँदै"] {
        if let Some(stem) = word.strip_suffix(suffix) {
            if stem.chars().count() >= 2 && has_known_infinitive_candidate(stem, lex) {
                return true;
            }
        }
    }

    if let Some(stem) = word.strip_suffix("ेन") {
        if stem.chars().count() >= 2 && has_known_infinitive_candidate(stem, lex) {
            return true;
        }
    }

    if let Some(stem) = word.strip_suffix("इयो") {
        if stem.chars().count() >= 2 && has_known_infinitive_candidate(stem, lex) {
            return true;
        }
    }

    if let Some(stem) = word.strip_suffix("यो") {
        if stem.chars().count() >= 2 && has_known_infinitive_candidate(stem, lex) {
            return true;
        }
    }

    false
}

fn should_offer_nearby_suggestion(word: &str, suggestion: &str) -> bool {
    let Some(w_first) = word.chars().next() else {
        return false;
    };
    let Some(s_first) = suggestion.chars().next() else {
        return false;
    };
    w_first == s_first && word.chars().next_back() == suggestion.chars().next_back()
}

fn is_bhayeko_colloquial_contraction(word: &str) -> bool {
    matches!(word, "भाको" | "नभाको")
}

/// Check a single word and return a diagnostic if it's incorrect.
///
/// Pipeline:
/// 1. Run prakriya::derive — authoritative Academy rules always win
/// 2. If derive has no opinion, consult kosha lexicon:
///    - Known word → confirmed correct (None)
///    - Unknown with close lexicon near-match → flagged as Ambiguous
///    - Other unknown word → not flagged (None)
///
/// Derive runs first because the sabdasakha lexicon contains observed word
/// forms (including common misspellings like राजनैतिक). Academy correction
/// rules are authoritative and must override lexicon presence.
pub(crate) fn check_word_impl(word: &str) -> Option<Diagnostic> {
    if word.is_empty() || is_numeric_token(word) {
        return None;
    }
    let rules = check_word_rules(word);
    check_word_impl_with_rules(word, rules)
}

pub(crate) fn check_word_impl_with_rules(
    word: &str,
    rules: Option<Diagnostic>,
) -> Option<Diagnostic> {
    if word.is_empty() || is_numeric_token(word) {
        return None;
    }

    if let Some(diagnostic) = rules {
        return Some(diagnostic);
    }

    let lex = kosha();
    if is_supported_stem(word, lex) {
        return None;
    }
    if is_bhayeko_colloquial_contraction(word) {
        return None;
    }
    if has_known_compound_split(word, lex) || has_supported_productive_verb_form(word, lex) {
        return None;
    }

    if let Some(suggestion) = lex.suggest_nearby(word, 1) {
        if suggestion == word {
            return None;
        }
        if !lex.is_correction_target(&suggestion) {
            return None;
        }
        if !should_offer_nearby_suggestion(word, &suggestion) {
            return None;
        }
        return Some(Diagnostic {
            evidence: crate::DiagnosticEvidence::Heuristic,
            span: (0, word.len()),
            incorrect: word.to_string(),
            correction: suggestion,
            rule: Rule::ShuddhaAshuddha("unknown"),
            explanation: "शब्द शब्दकोशमा भेटिएन; सम्भावित वर्तनी त्रुटि".to_string(),
            category: DiagnosticCategory::ShuddhaTable,
            kind: DiagnosticKind::Ambiguous,
            confidence: 0.72,
            alternate_reasons: Vec::new(),
        });
    }

    None
}

/// Only rule-backed corrections, before speculative suffix detachment.
pub(crate) fn check_word_rules(word: &str) -> Option<Diagnostic> {
    let hits = collect_rule_hits(word);
    if let Some(primary_hit) = hits.first() {
        let prakriya = &primary_hit.prakriya;
        let rule = prakriya
            .steps
            .first()
            .map(|s| s.rule)
            .unwrap_or(Rule::ShuddhaAshuddha("unknown"));
        let explanation = prakriya
            .steps
            .first()
            .map(|s| s.description.clone())
            .unwrap_or_default();
        let category = choose_diagnostic_category(prakriya.category, &rule);

        return Some(Diagnostic {
            evidence: rule_hit_evidence(primary_hit),
            span: (0, word.len()),
            incorrect: word.to_string(),
            correction: prakriya.output.clone(),
            rule,
            explanation,
            category,
            kind: prakriya.kind,
            confidence: 1.0,
            alternate_reasons: alternate_reasons_from_hits(&hits),
        });
    }

    None
}

pub(crate) fn alternate_reasons_from_hits(hits: &[RuleHit]) -> Vec<DiagnosticReason> {
    let mut reasons = Vec::new();
    for hit in hits.iter().skip(1) {
        let correction = hit.prakriya.output.clone();
        for step in &hit.prakriya.steps {
            let reason = DiagnosticReason::new(step.rule, step.description.clone())
                .with_correction(correction.clone())
                .with_category(hit.category);
            if !reasons.iter().any(|existing: &DiagnosticReason| {
                existing.rule == reason.rule
                    && existing.explanation == reason.explanation
                    && existing.correction == reason.correction
            }) {
                reasons.push(reason);
            }
        }
    }
    reasons
}

// Capture provenance while the RuleHit is available. Table-backed corrections
// remain exact even when their outward citation names a general orthography rule.
fn rule_hit_evidence(hit: &RuleHit) -> crate::DiagnosticEvidence {
    use crate::DiagnosticEvidence as Evidence;
    if hit.spec_id.is_none() {
        return Evidence::Exact;
    }
    match hit.prakriya.steps.first().map(|step| step.rule) {
        Some(Rule::ShuddhaAshuddha(_)) => Evidence::Exact,
        Some(Rule::VarnaVinyasNiyam(code)) if code.contains("-पदान्त") => {
            Evidence::Exact
        }
        Some(Rule::VarnaVinyasNiyam(code))
            if code.contains("-lex") || code.contains("-PS-Saisanik") || code == "3(ई)" =>
        {
            Evidence::CuratedInventory
        }
        _ => Evidence::Generalized,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostic::diagnostic_reason_category;
    use varnavinyas_prakriya::{Prakriya, RuleCategory, Step};

    #[test]
    fn builds_alternate_reasons_from_secondary_hits() {
        let hits = vec![
            RuleHit {
                spec_id: Some("primary"),
                priority: 10,
                category: RuleCategory::HrasvaDirgha,
                kind: DiagnosticKind::Error,
                prakriya: Prakriya::corrected(
                    "सूमार्ग",
                    "सुमार्ग",
                    vec![Step::new(
                        Rule::VarnaVinyasNiyam("3(क)(अ)-1"),
                        "उपसर्गबाट बनेका शब्दहरू ह्रस्व हुन्छन्",
                        "सूमार्ग",
                        "सुमार्ग",
                    )],
                )
                .with_metadata(RuleCategory::HrasvaDirgha, DiagnosticKind::Error),
            },
            RuleHit {
                spec_id: Some("secondary"),
                priority: 20,
                category: RuleCategory::ShaShaS,
                kind: DiagnosticKind::Error,
                prakriya: Prakriya::corrected(
                    "सूमार्ग",
                    "शुमार्ग",
                    vec![Step::new(
                        Rule::VarnaVinyasNiyam("3(ग)(अ)-1"),
                        "तालव्य श को प्रयोग",
                        "सूमार्ग",
                        "शुमार्ग",
                    )],
                )
                .with_metadata(RuleCategory::ShaShaS, DiagnosticKind::Error),
            },
        ];

        let reasons = alternate_reasons_from_hits(&hits);

        assert_eq!(reasons.len(), 1);
        assert_eq!(reasons[0].rule, Rule::VarnaVinyasNiyam("3(ग)(अ)-1"));
        assert_eq!(reasons[0].correction.as_deref(), Some("शुमार्ग"));
        assert_eq!(
            diagnostic_reason_category(&reasons[0]),
            DiagnosticCategory::ShaShaS
        );
    }

    #[test]
    fn nearby_suggestions_skip_non_correction_targets() {
        let diagnostic = check_word_impl("ओने");
        assert!(
            diagnostic
                .as_ref()
                .is_none_or(|diagnostic| diagnostic.correction != "ओठे"),
            "reviewed non-correction targets must not be offered: {diagnostic:?}"
        );
    }
}
