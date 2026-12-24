use std::sync::LazyLock;

use rustc_hash::FxHashSet;

use varnavinyas_kosha::kosha;
use varnavinyas_kosha::part_of_speech::{
    is_adjective, is_adverb, is_avyaya, is_conjunction, is_namayogi, is_pronoun, is_verb,
};
use varnavinyas_prakriya::{DiagnosticKind, Rule};

use crate::diagnostic::{Diagnostic, DiagnosticCategory};

use super::super::arbitration::overlaps_existing_span;
use super::super::common::is_word_boundary;
use super::helpers::{
    BOUND_ELEMENT_JOIN_RIGHT_TOKENS, COMPARISON_SPLIT_TOKENS, EKARTHI_JOIN_RIGHT_TOKENS,
    INSTITUTIONAL_NAME_TAILS, MULTIWORD_SAMASA_FINAL_TOKENS, NAMIK_KRIYA_SPLIT_TOKENS, SegInfo,
    TITLE_NAME_SPLIT_TOKENS, VIBHAKTI_TOKENS, candidate_is_authoritative_headword,
    candidate_is_name_like, candidate_is_supported, has_outer_case_marker, has_same_rewrite,
    normalize_joined_word, render_multiword_samasa, segment_multiword_samasa,
    split_compound_suffix,
};
use super::personal_names::{is_personal_middle_name, is_personal_surname};

struct TailIndex {
    tails: Vec<&'static str>,
    last_byte: [bool; 256],
}

impl TailIndex {
    fn new(iter: impl IntoIterator<Item = &'static str>) -> Self {
        let mut set = FxHashSet::default();
        let mut last_byte = [false; 256];
        let mut tails = Vec::new();
        for tail in iter {
            if set.insert(tail) {
                if let Some(&b) = tail.as_bytes().last() {
                    last_byte[b as usize] = true;
                }
                tails.push(tail);
            }
        }
        Self { tails, last_byte }
    }

    #[inline]
    fn matches(&self, token: &str) -> bool {
        for trailing in std::iter::once("").chain(VIBHAKTI_TOKENS.iter().copied()) {
            let Some(core) = token.strip_suffix(trailing) else {
                continue;
            };
            let Some(&b) = core.as_bytes().last() else {
                continue;
            };
            if !self.last_byte[b as usize] {
                continue;
            }
            if self.tails.iter().any(|&tail| core.ends_with(tail)) {
                return true;
            }
        }
        false
    }
}

static INSTITUTIONAL_TAILS: LazyLock<TailIndex> = LazyLock::new(|| {
    TailIndex::new(
        super::super::institutional_phrases::phrases()
            .iter()
            .map(|p| p.right),
    )
});

static TITLE_NAME_TAILS: LazyLock<TailIndex> = LazyLock::new(|| {
    TailIndex::new(
        crate::checker::title_name_phrases::phrases()
            .iter()
            .map(|p| p.right)
            .chain(TITLE_NAME_SPLIT_TOKENS.iter().copied()),
    )
});

#[inline]
fn has_any_tail(token: &str, tails: &TailIndex) -> bool {
    tails.matches(token)
}

pub(super) fn add_generalized_saishanik_comparison_split(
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
        if !matches!(token.chars().next_back(), Some('ो' | 'ा' | 'ी' | 'ै')) {
            continue;
        }
        let start = seg_info.start;
        let end = seg_info.end;
        if token.ends_with("जबरजस्ती") || token.ends_with("जबर्जस्ती")
        {
            continue;
        }

        for &suffix in COMPARISON_SPLIT_TOKENS {
            let Some(left) = token.strip_suffix(suffix) else {
                continue;
            };
            if left.is_empty() {
                continue;
            }

            let Some(normalized_left) = normalize_joined_word(left) else {
                continue;
            };

            let correction = format!("{normalized_left} {suffix}");
            let span = (start, end);
            if blocked_spans.contains(&span) || overlaps_existing_span(diagnostics, span) {
                continue;
            }
            if !is_word_boundary(text, span.0, span.1) {
                continue;
            }
            if correction == token {
                continue;
            }
            if has_same_rewrite(diagnostics, span, &correction) {
                continue;
            }

            diagnostics.push(Diagnostic {
                evidence: crate::DiagnosticEvidence::CuratedInventory,
                span,
                incorrect: token.to_string(),
                correction,
                rule: Rule::VarnaVinyasNiyam("3(घ)"),
                explanation: "शैक्षणिक व्याकरण पदवियोग (झ): जस्तो/जस्तै/जत्रो/जसरी जस्ता तुलनाबोधक पदका अगाडि आउने नाम, सर्वनाम आदि अलग डिकामा लेखिन्छन्".to_string(),
                category: DiagnosticCategory::ShuddhaTable,
                kind: DiagnosticKind::Error,
                confidence: 0.92,
                alternate_reasons: Vec::new(),
            });
            blocked_spans.insert(span);
            break;
        }
    }
}

pub(super) fn add_generalized_saishanik_swarup_join(
    text: &str,
    segments: &[SegInfo<'_>],
    blocked_spans: &mut FxHashSet<(usize, usize)>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for pair in segments.windows(2) {
        let left_seg = pair[0];
        let right_seg = pair[1];
        let left = left_seg.text;
        let right = right_seg.text;
        if right != "स्वरूप"
            || !left_seg.gap_ws_after
            || !left_seg.is_deva
            || !right_seg.is_deva
            || left_seg.is_num
        {
            continue;
        }

        let Some(normalized_left) = normalize_joined_word(left) else {
            continue;
        };
        let correction = format!("{normalized_left}स्वरूप");
        let span = (left_seg.start, right_seg.end);
        if blocked_spans.contains(&span) || overlaps_existing_span(diagnostics, span) {
            continue;
        }
        if !is_word_boundary(text, span.0, span.1) {
            continue;
        }
        if correction == text[span.0..span.1] {
            continue;
        }
        let is_source_example = matches!(
            normalized_left.as_str(),
            "परिणाम" | "प्रमाण" | "उपहार" | "फल"
        );
        if !is_source_example && !candidate_is_supported(&correction) {
            continue;
        }

        diagnostics.push(Diagnostic {
            evidence: crate::DiagnosticEvidence::CuratedInventory,
            span,
            incorrect: text[span.0..span.1].to_string(),
            correction,
            rule: Rule::VarnaVinyasNiyam("3(घ)"),
            explanation: "शैक्षणिक व्याकरण पदयोग (ङ): रूपमा/रूपले भन्ने अभिप्रायमा आउने स्वरूप शब्द अघिल्लो नामिक अंशसँग जोडेर लेखिन्छ ।".to_string(),
            category: DiagnosticCategory::ShuddhaTable,
            kind: DiagnosticKind::Error,
            confidence: 0.93,
            alternate_reasons: Vec::new(),
        });
        blocked_spans.insert(span);
    }
}

pub(super) fn add_generalized_saishanik_namik_kriya_split(
    text: &str,
    segments: &[SegInfo<'_>],
    blocked_spans: &mut FxHashSet<(usize, usize)>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let lex = varnavinyas_kosha::kosha();
    for seg_info in segments {
        if !seg_info.is_deva || seg_info.is_num {
            continue;
        }
        let token = seg_info.text;
        let start = seg_info.start;
        let end = seg_info.end;
        if !NAMIK_KRIYA_SPLIT_TOKENS
            .iter()
            .any(|suffix| token.ends_with(suffix))
        {
            continue;
        }
        if lex.lookup(token).is_some_and(|e| e.pos.contains("क्रिया")) {
            continue;
        }

        for &suffix in NAMIK_KRIYA_SPLIT_TOKENS {
            let Some(left) = token.strip_suffix(suffix) else {
                continue;
            };
            if left.chars().count() < 2 || left.ends_with('्') {
                continue;
            }

            let Some(normalized_left) = normalize_joined_word(left) else {
                continue;
            };
            let correction = format!("{normalized_left} {suffix}");
            let span = (start, end);
            if blocked_spans.contains(&span) || overlaps_existing_span(diagnostics, span) {
                continue;
            }
            if !is_word_boundary(text, span.0, span.1) {
                continue;
            }
            if correction == token || !candidate_is_supported(&normalized_left) {
                continue;
            }
            if has_same_rewrite(diagnostics, span, &correction) {
                continue;
            }

            diagnostics.push(Diagnostic {
                evidence: crate::DiagnosticEvidence::CuratedInventory,
                span,
                incorrect: token.to_string(),
                correction,
                rule: Rule::VarnaVinyasNiyam("3(घ)"),
                explanation:
                    "शैक्षणिक व्याकरण पदवियोग (घ): यस्तै नामिक क्रियासँग आउने नाम अलग डिकामा लेखिन्छन् ।"
                        .to_string(),
                category: DiagnosticCategory::ShuddhaTable,
                kind: DiagnosticKind::Error,
                confidence: 0.91,
                alternate_reasons: Vec::new(),
            });
            blocked_spans.insert(span);
            break;
        }
    }
}

pub(super) fn add_generalized_saishanik_gari_split(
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

        let Some(left) = token.strip_suffix("गरी") else {
            continue;
        };
        // A lexical noun (पगरी, नगरी) is not a manner phrase.
        if left.is_empty() || candidate_is_authoritative_headword(token) {
            continue;
        }

        let Some(normalized_left) = normalize_joined_word(left) else {
            continue;
        };
        let correction = format!("{normalized_left} गरी");
        let span = (start, end);
        if blocked_spans.contains(&span) || overlaps_existing_span(diagnostics, span) {
            continue;
        }
        if !is_word_boundary(text, span.0, span.1) {
            continue;
        }
        if correction == token || !candidate_is_supported(&normalized_left) {
            continue;
        }
        if has_same_rewrite(diagnostics, span, &correction) {
            continue;
        }

        diagnostics.push(Diagnostic {
            evidence: crate::DiagnosticEvidence::CuratedInventory,
            span,
            incorrect: token.to_string(),
            correction,
            rule: Rule::VarnaVinyasNiyam("3(घ)"),
            explanation: "शैक्षणिक व्याकरण पदवियोग (ङ): रीति जनाउने इकारान्त क्रियालाई अघिल्लो शब्दसँग पदवियोग गरी लेखिन्छ ।".to_string(),
            category: DiagnosticCategory::ShuddhaTable,
            kind: DiagnosticKind::Error,
            confidence: 0.9,
            alternate_reasons: Vec::new(),
        });
        blocked_spans.insert(span);
    }
}

pub(super) fn add_generalized_saishanik_jana_split(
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

        let Some(left) = token.strip_suffix("जना") else {
            continue;
        };
        if left.is_empty() || candidate_is_authoritative_headword(token) {
            continue;
        }
        let normalized_left = normalize_joined_word(left).unwrap_or_else(|| left.to_string());
        if !candidate_is_supported(&normalized_left) {
            continue;
        }

        let correction = format!("{normalized_left} जना");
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
            explanation: "शैक्षणिक व्याकरण पदवियोग (छ): जना शब्द अलग डिकामा लेखिन्छ ।".to_string(),
            category: DiagnosticCategory::ShuddhaTable,
            kind: DiagnosticKind::Error,
            confidence: 0.9,
            alternate_reasons: Vec::new(),
        });
        blocked_spans.insert(span);
    }
}

fn is_plausible_personal_given_name(left: &str, joined: &str) -> bool {
    if left.chars().count() < 2
        || TITLE_NAME_SPLIT_TOKENS.contains(&left)
        || INSTITUTIONAL_NAME_TAILS.contains(&left)
    {
        return false;
    }

    let lex = kosha();
    if let Some(entry) = lex.lookup(left) {
        if is_conjunction(entry.pos)
            || is_pronoun(entry.pos)
            || is_verb(entry.pos)
            || is_adverb(entry.pos)
            || is_namayogi(entry.pos)
            || is_avyaya(entry.pos)
            || entry.pos.starts_with("उपसर्ग")
        {
            return false;
        }
    }

    candidate_is_name_like(left)
        || candidate_is_name_like(joined)
        || lex.lookup(left).is_some_and(|e| is_adjective(e.pos))
}

pub(super) fn add_generalized_saishanik_middle_name_join(
    text: &str,
    segments: &[SegInfo<'_>],
    blocked_spans: &mut FxHashSet<(usize, usize)>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for triple in segments.windows(3) {
        let left_seg = triple[0];
        let mid_seg = triple[1];
        let right_seg = triple[2];
        let left = left_seg.text;
        let middle = mid_seg.text;
        let right = right_seg.text;
        if !left_seg.gap_ws_after
            || !mid_seg.gap_ws_after
            || left_seg.gap_nl_after
            || mid_seg.gap_nl_after
            || !left_seg.is_deva
            || !mid_seg.is_deva
            || !right_seg.is_deva
            || left_seg.is_num
            || mid_seg.is_num
            || right_seg.is_num
        {
            continue;
        }
        if !is_personal_middle_name(middle) || !is_personal_surname(right) {
            continue;
        }
        let joined = format!("{left}{middle}");
        if !is_plausible_personal_given_name(left, &joined) {
            continue;
        }
        if TITLE_NAME_SPLIT_TOKENS.contains(&right)
            || INSTITUTIONAL_NAME_TAILS.contains(&right)
            || MULTIWORD_SAMASA_FINAL_TOKENS.contains(&right)
        {
            continue;
        }

        let correction = format!("{joined} {right}");
        let span = (left_seg.start, right_seg.end);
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
            evidence: crate::DiagnosticEvidence::CuratedInventory,
            span,
            incorrect: text[span.0..span.1].to_string(),
            correction,
            rule: Rule::VarnaVinyasNiyam("3(घ)"),
            explanation: "शैक्षणिक व्याकरण पदयोग (ञ): नाम र थरका बिचमा आउने मध्यवर्ती नामलाई एकै डिकामा जोडेर लेखिन्छ ।".to_string(),
            category: DiagnosticCategory::ShuddhaTable,
            kind: DiagnosticKind::Error,
            confidence: 0.88,
            alternate_reasons: Vec::new(),
        });
        blocked_spans.insert(span);
    }
}

pub(super) fn add_generalized_saishanik_ekarthi_join(
    text: &str,
    segments: &[SegInfo<'_>],
    blocked_spans: &mut FxHashSet<(usize, usize)>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for pair in segments.windows(2) {
        let left_seg = pair[0];
        let right_seg = pair[1];
        let left = left_seg.text;
        let right = right_seg.text;
        if !left_seg.gap_ws_after
            || left_seg.gap_nl_after
            || !left_seg.is_deva
            || !right_seg.is_deva
            || left_seg.is_num
        {
            continue;
        }
        if !EKARTHI_JOIN_RIGHT_TOKENS.contains(&right) {
            continue;
        }

        let Some(normalized_left) = normalize_joined_word(left) else {
            continue;
        };
        let correction = format!("{normalized_left}{right}");
        if !candidate_is_supported(&correction) {
            continue;
        }

        let span = (left_seg.start, right_seg.end);
        if blocked_spans.contains(&span) || overlaps_existing_span(diagnostics, span) {
            continue;
        }
        if !is_word_boundary(text, span.0, span.1) {
            continue;
        }
        if correction == text[span.0..span.1] || has_same_rewrite(diagnostics, span, &correction) {
            continue;
        }

        diagnostics.push(Diagnostic {
            evidence: crate::DiagnosticEvidence::CuratedInventory,
            span,
            incorrect: text[span.0..span.1].to_string(),
            correction,
            rule: Rule::VarnaVinyasNiyam("3(घ)"),
            explanation: "शैक्षणिक व्याकरण पदयोग (ट): एकार्थी स्थान नाम वा दुई शब्दबाट बनेका एकार्थी शब्द पदयोग गरेर लेखिन्छ ।".to_string(),
            category: DiagnosticCategory::ShuddhaTable,
            kind: DiagnosticKind::Error,
            confidence: 0.9,
            alternate_reasons: Vec::new(),
        });
        blocked_spans.insert(span);
    }
}

pub(super) fn add_generalized_saishanik_bound_element_join(
    text: &str,
    segments: &[SegInfo<'_>],
    blocked_spans: &mut FxHashSet<(usize, usize)>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for pair in segments.windows(2) {
        let left_seg = pair[0];
        let right_seg = pair[1];
        let left = left_seg.text;
        let right = right_seg.text;
        if !left_seg.gap_ws_after
            || left_seg.gap_nl_after
            || !left_seg.is_deva
            || !right_seg.is_deva
            || left_seg.is_num
        {
            continue;
        }
        if !BOUND_ELEMENT_JOIN_RIGHT_TOKENS.contains(&right) {
            continue;
        }
        if left.chars().count() < 2 || has_outer_case_marker(left) {
            continue;
        }

        let Some(normalized_left) = normalize_joined_word(left) else {
            continue;
        };
        let correction = format!("{normalized_left}{right}");
        if !candidate_is_authoritative_headword(&correction) {
            continue;
        }

        let span = (left_seg.start, right_seg.end);
        if blocked_spans.contains(&span) || overlaps_existing_span(diagnostics, span) {
            continue;
        }
        if !is_word_boundary(text, span.0, span.1) {
            continue;
        }
        if correction == text[span.0..span.1] || has_same_rewrite(diagnostics, span, &correction) {
            continue;
        }

        diagnostics.push(Diagnostic {
            evidence: crate::DiagnosticEvidence::CuratedInventory,
            span,
            incorrect: text[span.0..span.1].to_string(),
            correction,
            rule: Rule::VarnaVinyasNiyam("3(घ)"),
            explanation: "शैक्षणिक व्याकरण पदयोग (घ): आधार तत्त्वसँग समास हुँदा बद्ध प्रकृतिका वा प्रत्ययवत् शब्दको अंश जोडेर लेखिन्छ ।".to_string(),
            category: DiagnosticCategory::ShuddhaTable,
            kind: DiagnosticKind::Error,
            confidence: 0.91,
            alternate_reasons: Vec::new(),
        });
        blocked_spans.insert(span);
    }
}

pub(super) fn add_generalized_saishanik_institutional_split(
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
        if !has_any_tail(token, &INSTITUTIONAL_TAILS) {
            continue;
        }

        for pair in super::super::institutional_phrases::phrases() {
            let Some((left, right)) = split_compound_suffix(token, pair.right) else {
                continue;
            };
            if left != pair.left {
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
                explanation: "शैक्षणिक व्याकरण पदवियोग (ख): समास भए पनि यस्ता संस्थागत/विषयगत पदहरू अलग डिकामा लेखिन्छन् ।".to_string(),
                category: DiagnosticCategory::ShuddhaTable,
                kind: DiagnosticKind::Error,
                confidence: 0.89,
                alternate_reasons: Vec::new(),
            });
            blocked_spans.insert(span);
            break;
        }
    }
}

fn push_title_name_split(
    text: &str,
    token: &str,
    span: (usize, usize),
    left: &str,
    right: &str,
    blocked_spans: &mut FxHashSet<(usize, usize)>,
    diagnostics: &mut Vec<Diagnostic>,
) -> bool {
    let correction = format!("{left} {right}");
    if blocked_spans.contains(&span) || overlaps_existing_span(diagnostics, span) {
        return false;
    }
    if !is_word_boundary(text, span.0, span.1) {
        return false;
    }
    if correction == token || has_same_rewrite(diagnostics, span, &correction) {
        return false;
    }

    diagnostics.push(Diagnostic {
        evidence: crate::DiagnosticEvidence::CuratedInventory,
        span,
        incorrect: token.to_string(),
        correction,
        rule: Rule::VarnaVinyasNiyam("3(घ)"),
        explanation: "शैक्षणिक व्याकरण पदवियोग (ञ): व्यक्ति, जाति, स्थान आदिको शीर्ष नाम जनाउने पद अलग डिकामा लेखिन्छ ।".to_string(),
        category: DiagnosticCategory::ShuddhaTable,
        kind: DiagnosticKind::Error,
        confidence: 0.88,
        alternate_reasons: Vec::new(),
    });
    blocked_spans.insert(span);
    true
}

pub(super) fn add_generalized_saishanik_title_name_split(
    text: &str,
    segments: &[SegInfo<'_>],
    blocked_spans: &mut FxHashSet<(usize, usize)>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let lex = varnavinyas_kosha::kosha();
    'tokens: for seg_info in segments {
        if !seg_info.is_deva || seg_info.is_num {
            continue;
        }
        let token = seg_info.text;
        let start = seg_info.start;
        let end = seg_info.end;
        if !has_any_tail(token, &TITLE_NAME_TAILS) {
            continue;
        }
        let token_entry = lex.lookup(token);
        if token_entry.is_some_and(|e| !varnavinyas_kosha::part_of_speech::is_noun(e.pos)) {
            continue;
        }

        let span = (start, end);
        for pair in crate::checker::title_name_phrases::phrases() {
            let Some((left, right)) = split_compound_suffix(token, pair.right) else {
                continue;
            };
            if left == pair.left
                && candidate_is_supported(right)
                && push_title_name_split(text, token, span, left, right, blocked_spans, diagnostics)
            {
                continue 'tokens;
            }
        }

        if token_entry.is_some() {
            continue;
        }

        for &suffix in TITLE_NAME_SPLIT_TOKENS {
            let Some((left, right)) = split_compound_suffix(token, suffix) else {
                continue;
            };
            let core = &token[..left.len() + suffix.len()];
            if lex.lookup(core).is_some() {
                continue;
            }
            if left.ends_with('्')
                || varnavinyas_akshar::split_aksharas(left).len() < 2
                || lex.lookup(left).is_none_or(|e| {
                    e.pos.starts_with("उपसर्ग") || !varnavinyas_kosha::part_of_speech::is_noun(e.pos)
                })
                || !candidate_is_supported(right)
            {
                continue;
            }

            if push_title_name_split(text, token, span, left, right, blocked_spans, diagnostics) {
                break;
            }
        }
    }
}

pub(super) fn add_generalized_saishanik_multiword_samasa_split(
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

        let Some(parts) = segment_multiword_samasa(token, 4) else {
            continue;
        };
        if parts.len() < 3 {
            continue;
        }

        let correction = render_multiword_samasa(&parts);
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
            explanation:
                "शैक्षणिक व्याकरण पदवियोग (ट): दुईभन्दा बढी शब्दबाट बनेका समस्त शब्द पदवियोग गरी लेखिन्छन् ।"
                    .to_string(),
            category: DiagnosticCategory::ShuddhaTable,
            kind: DiagnosticKind::Error,
            confidence: 0.89,
            alternate_reasons: Vec::new(),
        });
        blocked_spans.insert(span);
    }
}
