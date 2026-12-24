use rustc_hash::FxHashSet;

use varnavinyas_prakriya::{DiagnosticKind, Rule};

use crate::diagnostic::{Diagnostic, DiagnosticCategory};
use crate::tokenizer::AnalyzedToken;

use super::super::arbitration::overlaps_existing_span;
use super::super::common::is_word_boundary;
use super::super::particles::add_nipat_split_diagnostics;
use super::helpers::{
    PADABIYOG_VIBHAKTI_NAMAYOGI_SPLIT_TOKENS, SegInfo, candidate_is_authoritative_headword,
    candidate_supports_sarthak_dwitva_base, has_same_rewrite, normalize_joined_word,
    plausible_vibhakti_attached_left, split_exact_reduplication,
};

pub(super) fn add_generalized_padabiyog_subrule_2_vibhakti_pachhi_namayogi_split(
    text: &str,
    segments: &[SegInfo<'_>],
    blocked_spans: &mut FxHashSet<(usize, usize)>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for seg_info in segments {
        if !seg_info.is_deva || seg_info.is_num {
            continue;
        }
        let seg = seg_info.text;
        let start = seg_info.start;
        let end = seg_info.end;

        let mut suggestion = None;
        for &suffix in PADABIYOG_VIBHAKTI_NAMAYOGI_SPLIT_TOKENS {
            let Some(left) = seg.strip_suffix(suffix) else {
                continue;
            };
            if left.is_empty() {
                continue;
            }

            let normalized_left = normalize_joined_word(left).unwrap_or_else(|| left.to_string());
            if !plausible_vibhakti_attached_left(&normalized_left) {
                continue;
            }

            suggestion = Some(format!("{normalized_left} {suffix}"));
            break;
        }

        let Some(correction) = suggestion else {
            continue;
        };
        let span = (start, end);
        if blocked_spans.contains(&span) || overlaps_existing_span(diagnostics, span) {
            continue;
        }
        if !is_word_boundary(text, span.0, span.1) {
            continue;
        }
        if correction == seg || has_same_rewrite(diagnostics, span, &correction) {
            continue;
        }

        diagnostics.push(Diagnostic {
            evidence: crate::DiagnosticEvidence::CuratedInventory,
            span,
            incorrect: seg.to_string(),
            correction,
            rule: Rule::VarnaVinyasNiyam("3(घ)"),
            explanation: "शैक्षणिक व्याकरण पदवियोग (क): विभक्तिपछि आउने नामयोगी अलग डिकामा लेखिन्छन् ।"
                .to_string(),
            category: DiagnosticCategory::ShuddhaTable,
            kind: DiagnosticKind::Error,
            confidence: 0.91,
            alternate_reasons: Vec::new(),
        });
        blocked_spans.insert(span);
    }
}

pub(super) fn add_generalized_padabiyog_subrule_3_lagi_nimti_split(
    text: &str,
    segments: &[SegInfo<'_>],
    blocked_spans: &mut FxHashSet<(usize, usize)>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    add_generalized_padabiyog_vibhakti_split(text, segments, blocked_spans, diagnostics);
}

pub(super) fn add_generalized_padabiyog_subrule_4_nipat_split(
    text: &str,
    tokens: &[AnalyzedToken],
    analyzed: bool,
    blocked_spans: &mut FxHashSet<(usize, usize)>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    add_nipat_split_diagnostics(text, tokens, analyzed, blocked_spans, diagnostics);
}

pub(super) fn add_generalized_padabiyog_verb_complex_splits(
    text: &str,
    segments: &[SegInfo<'_>],
    blocked_spans: &mut FxHashSet<(usize, usize)>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    add_generalized_padabiyog_verb_complex_split(
        text,
        segments,
        blocked_spans,
        diagnostics,
        true,
        true,
        true,
    );
}

pub(super) fn add_generalized_padabiyog_subrule_10_sarthak_dwitva_split(
    text: &str,
    segments: &[SegInfo<'_>],
    blocked_spans: &mut FxHashSet<(usize, usize)>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for seg_info in segments {
        if !seg_info.is_deva || seg_info.is_num {
            continue;
        }
        let token = seg_info.text;
        let start = seg_info.start;
        let end = seg_info.end;

        let Some((left, right)) = split_exact_reduplication(token) else {
            continue;
        };
        if left != right {
            continue;
        }
        if candidate_is_authoritative_headword(token) {
            continue;
        }

        let normalized_left = normalize_joined_word(left).unwrap_or_else(|| left.to_string());
        if !candidate_supports_sarthak_dwitva_base(left, &normalized_left) {
            continue;
        }

        let correction = format!("{left} {right}");
        let span = (start, end);
        if blocked_spans.contains(&span) || overlaps_existing_span(diagnostics, span) {
            continue;
        }
        if !is_word_boundary(text, span.0, span.1) {
            continue;
        }
        if correction == token || has_same_rewrite(diagnostics, span, &correction) {
            continue;
        }

        diagnostics.push(Diagnostic {
            evidence: crate::DiagnosticEvidence::CuratedInventory,
            span,
            incorrect: token.to_string(),
            correction,
            rule: Rule::VarnaVinyasNiyam("3(घ)"),
            explanation: "शैक्षणिक व्याकरण पदवियोग (ग): सार्थक द्वित्व शब्द पदवियोग गरी लेखिन्छन् ।"
                .to_string(),
            category: DiagnosticCategory::ShuddhaTable,
            kind: DiagnosticKind::Error,
            confidence: 0.88,
            alternate_reasons: Vec::new(),
        });
        blocked_spans.insert(span);
    }
}

fn add_generalized_padabiyog_vibhakti_split(
    text: &str,
    segments: &[SegInfo<'_>],
    blocked_spans: &mut FxHashSet<(usize, usize)>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    // 3(घ)-पदवियोग-३: लागि, निम्ति र दुईओटा विभक्ति एकै ठाउँमा आएमा छुट्याएर
    for seg_info in segments {
        if !seg_info.is_deva {
            continue;
        }
        let seg = seg_info.text;
        if !matches!(seg.chars().next_back(), Some('ि' | 'ा')) {
            continue;
        }
        let start = seg_info.start;
        let end = seg_info.end;

        let suggestion = if let Some(prefix) = seg.strip_suffix("लागि") {
            if prefix.chars().count() >= 2 {
                Some(format!("{prefix} लागि"))
            } else {
                None
            }
        } else if let Some(prefix) = seg.strip_suffix("निम्ति") {
            if prefix.chars().count() >= 2 {
                Some(format!("{prefix} निम्ति"))
            } else {
                None
            }
        } else if let Some(prefix) = seg.strip_suffix("कामा") {
            // Require a supported host for the first case ending; the का
            // in ढोका/मौका/इलाका or the participle भएका is not a second विभक्ति.
            let host_with_ka = seg.strip_suffix("मा").unwrap_or("");
            if candidate_is_authoritative_headword(host_with_ka) {
                None
            } else if candidate_is_authoritative_headword(prefix) {
                Some(format!("{prefix}का मा"))
            } else {
                None
            }
        } else {
            None
        };

        let Some(correction) = suggestion else {
            continue;
        };
        let span = (start, end);
        if blocked_spans.contains(&span) || overlaps_existing_span(diagnostics, span) {
            continue;
        }
        if !is_word_boundary(text, span.0, span.1) {
            continue;
        }
        if correction == seg {
            continue;
        }

        diagnostics.push(Diagnostic {
            evidence: crate::DiagnosticEvidence::Generalized,
            span,
            incorrect: seg.to_string(),
            correction,
            rule: Rule::VarnaVinyasNiyam("3(घ)"),
            explanation: "पदयोग/पदवियोग [3(घ)-पदवियोग-३ | लागि/निम्ति/दोहोरो विभक्ति छुट्याएर]: जोडिएर आएको पद छुट्याएर लेख्नुपर्छ".to_string(),
            category: DiagnosticCategory::ShuddhaTable,
            kind: DiagnosticKind::Error,
            confidence: 0.90,
            alternate_reasons: Vec::new(),
        });
        blocked_spans.insert(span);
    }
}

fn add_generalized_padabiyog_verb_complex_split(
    text: &str,
    segments: &[SegInfo<'_>],
    blocked_spans: &mut FxHashSet<(usize, usize)>,
    diagnostics: &mut Vec<Diagnostic>,
    include_aspect: bool,
    include_ne_future: bool,
    include_nu_modal: bool,
) {
    // 3(घ)-पदवियोग-६/७/९:
    // - अपूर्ण/पूर्ण पक्ष जनाउने क्रियापद छुट्याएर
    // - 'ने छ' भविष्यत् कालबोधक क्रियापद छुट्याएर
    // - 'नु'/'न' पछि आउने क्रियापद छुट्याएर
    const AUX_SUFFIXES: &[&str] = &[
        "छन्",
        "छौ",
        "छु",
        "छ",
        "थिए",
        "थियो",
        "थिई",
        "थिइन्",
        "थिइ",
        "थें",
    ];
    const MODAL_SUFFIXES: &[&str] = &["सक्छन्", "सक्छु", "सक्छौ", "सक्छ", "सक्दैन"];

    for seg_info in segments {
        if !seg_info.is_deva {
            continue;
        }
        let seg = seg_info.text;
        if !matches!(
            seg.chars().next_back(),
            Some('्' | 'न' | 'ौ' | 'ु' | 'छ' | 'ए' | 'ो' | 'ई' | 'इ' | 'ं')
        ) {
            continue;
        }
        let start = seg_info.start;
        let end = seg_info.end;

        let mut candidate: Option<(String, &'static str)> = None;

        for &aux in AUX_SUFFIXES {
            if let Some(prefix) = seg.strip_suffix(aux) {
                if prefix.chars().count() < 2 {
                    continue;
                }
                let is_aspect = prefix.ends_with("दै")
                    || prefix.ends_with("दो")
                    || prefix.ends_with("को")
                    || prefix.ends_with("का")
                    || prefix.ends_with("की");
                let is_ne_future = prefix.ends_with("ने");
                if include_aspect && is_aspect {
                    candidate = Some((
                        format!("{prefix} {aux}"),
                        "3(घ)-पदवियोग-६ | पक्षसूचक क्रियापद छुट्याएर",
                    ));
                    break;
                }
                if include_ne_future && is_ne_future {
                    candidate = Some((format!("{prefix} {aux}"), "3(घ)-पदवियोग-७ | 'ने छ' छुट्याएर"));
                    break;
                }
            }
        }

        if include_nu_modal && candidate.is_none() {
            for &modal in MODAL_SUFFIXES {
                if let Some(prefix) = seg.strip_suffix(modal) {
                    if prefix.ends_with("नु") || prefix.ends_with('न') {
                        candidate = Some((
                            format!("{prefix} {modal}"),
                            "3(घ)-पदवियोग-९ | 'नु'/'न' पछि क्रियापद छुट्याएर",
                        ));
                        break;
                    }
                }
            }
        }

        let Some((correction, subrule)) = candidate else {
            continue;
        };
        if correction == seg {
            continue;
        }
        let span = (start, end);
        if blocked_spans.contains(&span) || overlaps_existing_span(diagnostics, span) {
            continue;
        }
        if !is_word_boundary(text, span.0, span.1) {
            continue;
        }

        diagnostics.push(Diagnostic {
            evidence: crate::DiagnosticEvidence::Generalized,
            span,
            incorrect: seg.to_string(),
            correction,
            rule: Rule::VarnaVinyasNiyam("3(घ)"),
            explanation: format!("पदयोग/पदवियोग [{subrule}]: क्रियापद पद छुट्याएर लेख्नुपर्छ"),
            category: DiagnosticCategory::ShuddhaTable,
            kind: DiagnosticKind::Error,
            confidence: 0.90,
            alternate_reasons: Vec::new(),
        });
        blocked_spans.insert(span);
    }
}
