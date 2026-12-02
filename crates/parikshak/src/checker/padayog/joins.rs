use std::collections::HashSet;

use varnavinyas_prakriya::{DiagnosticKind, Rule};

use crate::diagnostic::{Diagnostic, DiagnosticCategory};
use crate::tokenizer::AnalyzedToken;

use super::super::arbitration::overlaps_existing_span;
use super::super::common::{is_devanagari_word, is_numeric_segment, is_word_boundary};
use super::helpers::{
    NAMAYOGI_TOKENS, PRATYAYA_TOKENS, VIBHAKTI_TOKENS, candidate_can_host_namayogi,
    candidate_is_conjunction, candidate_is_name_like, has_outer_case_marker, has_same_rewrite,
    has_whitespace_gap, left_supports_pratyaya_join, normalize_joined_word, starts_with_namayogi,
    token_segments,
};

pub(super) fn add_generalized_padayog_subrule_2_pratyaya_join(
    text: &str,
    tokens: &[AnalyzedToken],
    blocked_spans: &mut HashSet<(usize, usize)>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    add_generalized_padayog_pratyaya_join(text, tokens, blocked_spans, diagnostics);
}

pub(super) fn add_generalized_padayog_subrule_3_vibhakti_join(
    text: &str,
    tokens: &[AnalyzedToken],
    blocked_spans: &mut HashSet<(usize, usize)>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    add_generalized_padayog_vibhakti_join(text, tokens, blocked_spans, diagnostics);
}

pub(super) fn add_generalized_padayog_subrule_4_namayogi_join(
    text: &str,
    tokens: &[AnalyzedToken],
    blocked_spans: &mut HashSet<(usize, usize)>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    add_generalized_padayog_layered_join(text, tokens, blocked_spans, diagnostics);
    add_generalized_padayog_namayogi_join(text, tokens, blocked_spans, diagnostics);
}

pub(super) fn add_generalized_padayog_subrule_9_samyogak_join(
    text: &str,
    tokens: &[AnalyzedToken],
    blocked_spans: &mut HashSet<(usize, usize)>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    add_generalized_padayog_conjunction_join(text, tokens, blocked_spans, diagnostics);
}

pub(super) fn add_generalized_padayog_subrule_11_sarah_join(
    text: &str,
    tokens: &[AnalyzedToken],
    blocked_spans: &mut HashSet<(usize, usize)>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    // Notice 3(घ)-पदयोग-११ applies to comparison use of सरह. The school
    // grammar's separate जस्तो/जस्तै/जत्रो/जसरी family is unchanged. Require
    // a whole noun headword; an inflected or merely guessed host is insufficient.
    let segments = token_segments(text, tokens).collect::<Vec<_>>();
    for pair in segments.windows(2) {
        let (left, lstart, _) = pair[0];
        let (right, _, rend) = pair[1];
        if right != "सरह"
            || !has_whitespace_gap(text, pair[0], pair[1])
            || !is_devanagari_word(left)
            || !candidate_is_name_like(left)
        {
            continue;
        }
        let Some(correction) = normalize_joined_word(&format!("{left}{right}")) else {
            continue;
        };
        let span = (lstart, rend);
        if blocked_spans.contains(&span) || overlaps_existing_span(diagnostics, span) {
            continue;
        }
        diagnostics.push(Diagnostic {
            evidence: crate::DiagnosticEvidence::Generalized,
            span,
            incorrect: text[lstart..rend].to_string(),
            correction,
            rule: Rule::VarnaVinyasNiyam("3(घ)"),
            explanation: "पदयोग/पदवियोग [3(घ)-पदयोग-११ | सरह तुलना पद जोडेर लेख्नुपर्छ]: नामसँग तुलना जनाउने सरह जोडेर लेख्नुपर्छ".to_string(),
            category: DiagnosticCategory::ShuddhaTable,
            kind: DiagnosticKind::Error,
            confidence: 0.92,
            alternate_reasons: Vec::new(),
        });
        blocked_spans.insert(span);
    }
}

fn is_double_vibhakti_join(left: &str, right: &str) -> bool {
    right == "मा"
        && (has_outer_case_marker(left)
            || matches!(
                left,
                "मेरा"
                    | "तेरा"
                    | "हाम्रा"
                    | "तिम्रा"
                    | "उसका"
                    | "उनका"
                    | "तपाईँका"
            ))
}

fn add_generalized_padayog_layered_join(
    text: &str,
    tokens: &[AnalyzedToken],
    blocked_spans: &mut HashSet<(usize, usize)>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let segments = token_segments(text, tokens).collect::<Vec<_>>();

    for pair in segments.windows(2) {
        let (left, lstart, _) = pair[0];
        let (right, _, rend) = pair[1];
        if !has_whitespace_gap(text, pair[0], pair[1]) {
            continue;
        }
        if !is_devanagari_word(left) || !is_devanagari_word(right) {
            continue;
        }
        if is_numeric_segment(left) {
            continue;
        }
        let correction = if VIBHAKTI_TOKENS.contains(&right) {
            if is_double_vibhakti_join(left, right) || candidate_is_conjunction(left) {
                continue;
            }
            let Some(correction) = normalize_joined_word(&format!("{left}{right}")) else {
                continue;
            };
            correction
        } else if starts_with_namayogi(right) {
            if right.starts_with("सम्म") && has_outer_case_marker(left) {
                continue;
            }
            if !candidate_can_host_namayogi(left) {
                continue;
            }
            let Some(correction) = normalize_joined_word(&format!("{left}{right}")) else {
                continue;
            };
            correction
        } else {
            continue;
        };

        let span = (lstart, rend);
        if !is_word_boundary(text, span.0, span.1) {
            continue;
        }
        if correction == text[span.0..span.1] {
            continue;
        }
        if has_same_rewrite(diagnostics, span, &correction) {
            continue;
        }

        let (subrule, explanation) = if starts_with_namayogi(right) {
            (
                "3(घ)-पदयोग-४",
                "पदयोग/पदवियोग [3(घ)-पदयोग-४ | नामयोगी जोडेर लेख्नुपर्छ]: भित्री जोडाइ मिलाएर नामयोगी पद क्रमशः जोडेर लेख्नुपर्छ",
            )
        } else {
            (
                "3(घ)-पदयोग-३",
                "पदयोग/पदवियोग [3(घ)-पदयोग-३ | विभक्ति जोडेर लेख्नुपर्छ]: भित्री जोडाइ मिलाएर विभक्ति पद जोडेर लेख्नुपर्छ",
            )
        };

        diagnostics.push(Diagnostic {
            evidence: crate::DiagnosticEvidence::Generalized,
            span,
            incorrect: text[span.0..span.1].to_string(),
            correction,
            rule: Rule::VarnaVinyasNiyam("3(घ)"),
            explanation: explanation.to_string(),
            category: DiagnosticCategory::ShuddhaTable,
            kind: DiagnosticKind::Error,
            confidence: if subrule == "3(घ)-पदयोग-४" {
                0.94
            } else {
                0.93
            },
            alternate_reasons: Vec::new(),
        });
        blocked_spans.insert(span);
    }

    for triple in segments.windows(3) {
        let (left, lstart, _) = triple[0];
        let (mid, _, _) = triple[1];
        let (right, _, rend) = triple[2];
        if !has_whitespace_gap(text, triple[0], triple[1])
            || !has_whitespace_gap(text, triple[1], triple[2])
        {
            continue;
        }
        if !is_devanagari_word(left) || !is_devanagari_word(mid) || !is_devanagari_word(right) {
            continue;
        }
        if is_numeric_segment(left) || is_numeric_segment(mid) {
            continue;
        }
        if !VIBHAKTI_TOKENS.contains(&right) {
            continue;
        }
        if !candidate_can_host_namayogi(left) {
            continue;
        }

        let inner = match normalize_joined_word(&format!("{mid}{right}")) {
            Some(inner) if starts_with_namayogi(&inner) => inner,
            _ => continue,
        };
        if inner.starts_with("सम्म") && has_outer_case_marker(left) {
            continue;
        }

        let Some(correction) = normalize_joined_word(&format!("{left}{inner}")) else {
            continue;
        };

        let span = (lstart, rend);
        if !is_word_boundary(text, span.0, span.1) {
            continue;
        }
        if correction == text[span.0..span.1] {
            continue;
        }
        if has_same_rewrite(diagnostics, span, &correction) {
            continue;
        }

        diagnostics.push(Diagnostic {
            evidence: crate::DiagnosticEvidence::Generalized,
            span,
            incorrect: text[span.0..span.1].to_string(),
            correction,
            rule: Rule::VarnaVinyasNiyam("3(घ)"),
            explanation: "पदयोग/पदवियोग [3(घ)-पदयोग-४ | नामयोगी जोडेर लेख्नुपर्छ]: भित्री जोडाइ मिलाएर नामयोगी पद क्रमशः जोडेर लेख्नुपर्छ".to_string(),
            category: DiagnosticCategory::ShuddhaTable,
            kind: DiagnosticKind::Error,
            confidence: 0.94,
            alternate_reasons: Vec::new(),
        });
        blocked_spans.insert(span);
    }
}

fn add_generalized_padayog_vibhakti_join(
    text: &str,
    tokens: &[AnalyzedToken],
    blocked_spans: &mut HashSet<(usize, usize)>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    // 3(घ)-पदयोग-३: सबै विभक्तिहरू जोडेर लेख्नुपर्छ
    let segments = token_segments(text, tokens).collect::<Vec<_>>();

    for pair in segments.windows(2) {
        let (left, lstart, _) = pair[0];
        let (right, _, rend) = pair[1];
        if !has_whitespace_gap(text, pair[0], pair[1]) {
            continue;
        }
        if !is_devanagari_word(left) || !is_devanagari_word(right) {
            continue;
        }
        if is_numeric_segment(left) {
            continue;
        }
        if !VIBHAKTI_TOKENS.contains(&right)
            || is_double_vibhakti_join(left, right)
            || candidate_is_conjunction(left)
        {
            continue;
        }

        let Some(candidate) = normalize_joined_word(&format!("{left}{right}")) else {
            continue;
        };

        let span = (lstart, rend);
        if blocked_spans.contains(&span) || overlaps_existing_span(diagnostics, span) {
            continue;
        }
        if !is_word_boundary(text, span.0, span.1) {
            continue;
        }
        if candidate == text[span.0..span.1] {
            continue;
        }
        if has_same_rewrite(diagnostics, span, &candidate) {
            continue;
        }

        diagnostics.push(Diagnostic {
            evidence: crate::DiagnosticEvidence::Generalized,
            span,
            incorrect: text[span.0..span.1].to_string(),
            correction: candidate,
            rule: Rule::VarnaVinyasNiyam("3(घ)"),
            explanation:
                "पदयोग/पदवियोग [3(घ)-पदयोग-३ | विभक्ति जोडेर लेख्नुपर्छ]: सामान्य विभक्ति पद जोडेर लेख्नुपर्छ"
                    .to_string(),
            category: DiagnosticCategory::ShuddhaTable,
            kind: DiagnosticKind::Error,
            confidence: 0.92,
            alternate_reasons: Vec::new(),
        });
        blocked_spans.insert(span);
    }
}

fn add_generalized_padayog_pratyaya_join(
    text: &str,
    tokens: &[AnalyzedToken],
    blocked_spans: &mut HashSet<(usize, usize)>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let segments = token_segments(text, tokens).collect::<Vec<_>>();

    for pair in segments.windows(2) {
        let (left, lstart, _) = pair[0];
        let (right, _, rend) = pair[1];
        if !has_whitespace_gap(text, pair[0], pair[1]) {
            continue;
        }
        if !is_devanagari_word(left) || !is_devanagari_word(right) {
            continue;
        }
        if is_numeric_segment(left) {
            continue;
        }
        let Some(normalized_right) = normalize_honorific_suffix_like(right) else {
            continue;
        };
        if !left_supports_pratyaya_join(left) {
            continue;
        }

        let correction = format!("{left}{normalized_right}");
        let span = (lstart, rend);
        if blocked_spans.contains(&span) || overlaps_existing_span(diagnostics, span) {
            continue;
        }
        if !is_word_boundary(text, span.0, span.1) {
            continue;
        }
        if correction == text[span.0..span.1] {
            continue;
        }
        if has_same_rewrite(diagnostics, span, &correction) {
            continue;
        }

        diagnostics.push(Diagnostic {
            evidence: if right == normalized_right { crate::DiagnosticEvidence::Generalized } else { crate::DiagnosticEvidence::CuratedInventory },
            span,
            incorrect: text[span.0..span.1].to_string(),
            correction,
            rule: Rule::VarnaVinyasNiyam("3(घ)"),
            explanation: if right == normalized_right {
                "पदयोग/पदवियोग [3(घ)-पदयोग-२ | प्रत्यय जोडेर लेख्नुपर्छ]: मान्य आधार शब्दसँग मानार्थक प्रत्यय जोडेर लेख्नुपर्छ".to_string()
            } else {
                "शैक्षणिक व्याकरणअनुसार मानार्थक प्रत्ययका रूपमा 'ज्यू' रूप प्रयोग गरी जोडेर लेख्नुपर्छ".to_string()
            },
            category: DiagnosticCategory::ShuddhaTable,
            kind: DiagnosticKind::Error,
            confidence: 0.91,
            alternate_reasons: Vec::new(),
        });
        blocked_spans.insert(span);
    }
}

fn normalize_honorific_suffix_like(token: &str) -> Option<String> {
    if PRATYAYA_TOKENS.contains(&token) {
        return Some(token.to_string());
    }

    let suffixes = ["हरू", "हरु", "को", "की", "का", "लाई", "ले", "मा", "बाट", "देखि"];

    if let Some(rest) = token.strip_prefix("ज्यू") {
        if rest.is_empty() || suffixes.contains(&rest) {
            return Some(token.to_string());
        }
    }

    if let Some(rest) = token.strip_prefix("ज्यु") {
        if rest.is_empty() || suffixes.contains(&rest) {
            return Some(format!("ज्यू{rest}"));
        }
    }

    None
}

fn add_generalized_padayog_namayogi_join(
    text: &str,
    tokens: &[AnalyzedToken],
    blocked_spans: &mut HashSet<(usize, usize)>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let segments = token_segments(text, tokens).collect::<Vec<_>>();

    for pair in segments.windows(2) {
        let (left, lstart, _) = pair[0];
        let (right, _, rend) = pair[1];
        if !has_whitespace_gap(text, pair[0], pair[1]) {
            continue;
        }
        if !is_devanagari_word(left) || !is_devanagari_word(right) {
            continue;
        }
        if is_numeric_segment(left) {
            continue;
        }
        if !NAMAYOGI_TOKENS.contains(&right) {
            continue;
        }
        if right == "सम्म" && has_outer_case_marker(left) {
            continue;
        }
        if !candidate_can_host_namayogi(left) {
            continue;
        }

        let Some(correction) = normalize_joined_word(&format!("{left}{right}")) else {
            continue;
        };

        let span = (lstart, rend);
        if blocked_spans.contains(&span) || overlaps_existing_span(diagnostics, span) {
            continue;
        }
        if !is_word_boundary(text, span.0, span.1) {
            continue;
        }
        if correction == text[span.0..span.1] {
            continue;
        }
        if has_same_rewrite(diagnostics, span, &correction) {
            continue;
        }

        diagnostics.push(Diagnostic {
            evidence: crate::DiagnosticEvidence::Generalized,
            span,
            incorrect: text[span.0..span.1].to_string(),
            correction,
            rule: Rule::VarnaVinyasNiyam("3(घ)"),
            explanation:
                "पदयोग/पदवियोग [3(घ)-पदयोग-४ | नामयोगी जोडेर लेख्नुपर्छ]: सामान्य नामयोगी पद जोडेर लेख्नुपर्छ"
                    .to_string(),
            category: DiagnosticCategory::ShuddhaTable,
            kind: DiagnosticKind::Error,
            confidence: 0.92,
            alternate_reasons: Vec::new(),
        });
        blocked_spans.insert(span);
    }
}

fn add_generalized_padayog_conjunction_join(
    text: &str,
    tokens: &[AnalyzedToken],
    blocked_spans: &mut HashSet<(usize, usize)>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    // 3(घ)-पदयोग-९: केही संयोजकहरू जोडेर लेख्नुपर्छ
    const JOINS: &[(&str, &str, &str)] = &[
        ("किन", "भने", "किनभने"),
        ("ताप", "नि", "तापनि"),
        ("यद्य", "पि", "यद्यपि"),
        ("तथा", "पि", "तथापि"),
    ];
    let segments = token_segments(text, tokens).collect::<Vec<_>>();
    for pair in segments.windows(2) {
        let (left, lstart, _) = pair[0];
        let (right, _, rend) = pair[1];
        if !has_whitespace_gap(text, pair[0], pair[1]) {
            continue;
        }
        for &(a, b, joined) in JOINS {
            if left != a || right != b {
                continue;
            }
            let span = (lstart, rend);
            if blocked_spans.contains(&span) || overlaps_existing_span(diagnostics, span) {
                continue;
            }
            if !is_word_boundary(text, span.0, span.1) {
                continue;
            }
            diagnostics.push(Diagnostic {
                evidence: crate::DiagnosticEvidence::Generalized,
                span,
                incorrect: text[span.0..span.1].to_string(),
                correction: joined.to_string(),
                rule: Rule::VarnaVinyasNiyam("3(घ)"),
                explanation:
                    "पदयोग/पदवियोग [3(घ)-पदयोग-९ | संयोजक जोडेर लेख्नुपर्छ]: संयोजक पद जोडेर लेख्नुपर्छ"
                        .to_string(),
                category: DiagnosticCategory::ShuddhaTable,
                kind: DiagnosticKind::Error,
                confidence: 0.94,
                alternate_reasons: Vec::new(),
            });
            blocked_spans.insert(span);
        }
    }
}
