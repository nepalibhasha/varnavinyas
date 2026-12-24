use rustc_hash::FxHashSet;

use varnavinyas_kosha::kosha;
use varnavinyas_prakriya::{DiagnosticKind, Rule};
use varnavinyas_shabda::{Origin, classify, has_supported_analysis};

use crate::diagnostic::{Diagnostic, DiagnosticCategory};
use crate::tokenizer::{
    AnalyzedToken, is_devanagari_word_text, is_numeric_text, lazy_analyzed_surface,
    should_prefer_whole_word_over_short_nipat_split,
};

use super::common::is_word_boundary;
use super::padayog_rules::PADAYOG_PADABIYOG_RULES;

const WORD_BOUND_NIPAT_SPLIT_TOKENS: &[&str] = &["चाहिँ", "झैँ", "नै", "पो", "नि", "त", "ल"];
const WORD_BOUND_NIPAT_SPLIT_TAILS: &[&str] = &["ाहिँ", "ैँ", "ै", "ो", "ि", "त", "ल"];
const SENTENCE_BOUND_NIPAT_REFERENCE_TOKENS: &[&str] = &[
    "अँ",
    "अरे",
    "ए",
    "कि",
    "के",
    "क्या",
    "क्यार",
    "खै",
    "नाइँ",
    "यारे",
    "लौ",
    "र",
    "रे",
    "सके",
    "हँ",
    "हगि",
    "है",
];
// Keep auto-splitting conservative for वाक्याश्रित निपात. Very short or highly
// polyfunctional particles like 'र', 'के', 'कि', 'रे', 'है' need stronger
// sentence analysis than this local suffix-based pass currently has.
const SENTENCE_BOUND_NIPAT_SPLIT_TOKENS: &[&str] =
    &["अरे", "क्या", "क्यार", "खै", "नाइँ", "यारे", "सके", "हगि"];

fn suffix_left_candidates<'a>(token: &'a str, suffix: &str) -> [Option<&'a str>; 2] {
    let mut candidates = [None; 2];
    let mut len = 0;

    if let Some(left) = token.strip_suffix(suffix) {
        if !left.is_empty() {
            candidates[len] = Some(left);
            len += 1;
        }
    }

    let mut suffix_chars = suffix.chars();
    let Some(onset) = suffix_chars.next() else {
        return candidates;
    };
    let tail = suffix_chars.as_str();
    if tail.is_empty() {
        return candidates;
    }

    if let Some(left) = token.strip_suffix(tail) {
        if !left.is_empty()
            && left.ends_with(onset)
            && token.chars().count() > suffix.chars().count()
            && candidates[0] != Some(left)
        {
            candidates[len] = Some(left);
        }
    }

    candidates
}

pub(super) fn add_nipat_split_diagnostics(
    text: &str,
    tokens: &[AnalyzedToken],
    analyzed: bool,
    blocked_spans: &mut FxHashSet<(usize, usize)>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    debug_assert!(
        SENTENCE_BOUND_NIPAT_SPLIT_TOKENS
            .iter()
            .all(|suffix| SENTENCE_BOUND_NIPAT_REFERENCE_TOKENS.contains(suffix))
    );

    let lex = kosha();
    for token in tokens {
        let src = &text[token.start..token.end];
        let could_match = WORD_BOUND_NIPAT_SPLIT_TAILS
            .iter()
            .any(|tail| src.ends_with(tail))
            || SENTENCE_BOUND_NIPAT_SPLIT_TOKENS
                .iter()
                .any(|suffix| src.ends_with(suffix));
        if !analyzed && !could_match {
            continue;
        }
        let surface = if analyzed {
            token.surface()
        } else {
            lazy_analyzed_surface(src, lex)
        };
        let word = surface.as_ref();
        if !is_devanagari_word_text(word) || is_numeric_text(word) {
            continue;
        }

        if add_word_bound_nipat_split(
            word,
            token.start,
            token.end,
            text,
            blocked_spans,
            diagnostics,
        ) {
            continue;
        }

        let _ = add_sentence_bound_nipat_split(
            word,
            token.start,
            token.end,
            text,
            blocked_spans,
            diagnostics,
        );
    }
}

fn add_word_bound_nipat_split(
    token: &str,
    start: usize,
    end: usize,
    text: &str,
    blocked_spans: &mut FxHashSet<(usize, usize)>,
    diagnostics: &mut Vec<Diagnostic>,
) -> bool {
    if !WORD_BOUND_NIPAT_SPLIT_TAILS
        .iter()
        .any(|tail| token.ends_with(tail))
    {
        return false;
    }

    let mut protection_checked = false;
    for &suffix in WORD_BOUND_NIPAT_SPLIT_TOKENS {
        for left in suffix_left_candidates(token, suffix).into_iter().flatten() {
            if !protection_checked {
                if kosha().is_rule_protected(token) || has_tatsam_padanta_halanta_restoration(token)
                {
                    return false;
                }
                protection_checked = true;
            }
            let normalized_left = normalize_joined_word(left).unwrap_or_else(|| left.to_string());
            if !candidate_is_supported(left) && !candidate_is_supported(&normalized_left) {
                continue;
            }

            if matches!(suffix, "त" | "ल") && normalized_left.chars().count() < 2 {
                continue;
            }
            if matches!(suffix, "नै") && candidate_is_lexically_attested(token) {
                continue;
            }
            if matches!(suffix, "त" | "ल" | "नि") && candidate_is_supported(token) {
                continue;
            }
            if should_prefer_whole_word_over_short_nipat_split(left, suffix, kosha()) {
                continue;
            }

            let correction = format!("{left} {suffix}");
            if !push_nipat_diagnostic(
                token,
                correction,
                start,
                end,
                text,
                blocked_spans,
                diagnostics,
                "शैक्षणिक व्याकरण पदवियोग (च): शब्दाश्रित निपातहरू पदवियोग गरी लेखिन्छन् ।",
                if matches!(suffix, "त" | "ल" | "नि") {
                    0.86
                } else {
                    0.9
                },
            ) {
                continue;
            }
            return true;
        }
    }

    false
}

fn add_sentence_bound_nipat_split(
    token: &str,
    start: usize,
    end: usize,
    text: &str,
    blocked_spans: &mut FxHashSet<(usize, usize)>,
    diagnostics: &mut Vec<Diagnostic>,
) -> bool {
    if !SENTENCE_BOUND_NIPAT_SPLIT_TOKENS
        .iter()
        .any(|suffix| token.ends_with(suffix))
    {
        return false;
    }
    if candidate_is_lexically_attested(token) {
        return false;
    }

    for &suffix in SENTENCE_BOUND_NIPAT_SPLIT_TOKENS {
        let Some(left) = token.strip_suffix(suffix) else {
            continue;
        };
        if left.is_empty() {
            continue;
        }

        let normalized_left = normalize_joined_word(left).unwrap_or_else(|| left.to_string());
        if !candidate_is_supported(&normalized_left) {
            continue;
        }

        let correction = format!("{left} {suffix}");
        if !push_nipat_diagnostic(
            token,
            correction,
            start,
            end,
            text,
            blocked_spans,
            diagnostics,
            "शैक्षणिक व्याकरण पदवियोग (च): वाक्याश्रित निपातहरू पदवियोग गरी लेखिन्छन् ।",
            0.88,
        ) {
            continue;
        }
        return true;
    }

    false
}

#[allow(clippy::too_many_arguments)]
fn push_nipat_diagnostic(
    token: &str,
    correction: String,
    start: usize,
    end: usize,
    text: &str,
    blocked_spans: &mut FxHashSet<(usize, usize)>,
    diagnostics: &mut Vec<Diagnostic>,
    explanation: &str,
    confidence: f32,
) -> bool {
    let span = (start, end);
    let overlaps_other_span = diagnostics
        .iter()
        .filter(|d| !matches!(d.kind, DiagnosticKind::Ambiguous))
        .any(|d| d.span != span && d.span.0 < span.1 && span.0 < d.span.1);
    if overlaps_other_span {
        return false;
    }
    if !is_word_boundary(text, span.0, span.1) {
        return false;
    }
    if correction == token || has_same_rewrite(diagnostics, span, &correction) {
        return false;
    }

    // Exact source examples retain their authority even when a word-level
    // candidate has already blocked the fixed-phrase pass (ऊनि -> ऊ नि).
    let evidence = if PADAYOG_PADABIYOG_RULES
        .iter()
        .flat_map(|rule| rule.rewrites)
        .any(|rewrite| rewrite.incorrect == token && rewrite.correct == correction)
    {
        crate::DiagnosticEvidence::Exact
    } else {
        crate::DiagnosticEvidence::Generalized
    };
    diagnostics.push(Diagnostic {
        evidence,
        span,
        incorrect: token.to_string(),
        correction,
        rule: Rule::VarnaVinyasNiyam("3(घ)"),
        explanation: explanation.to_string(),
        category: DiagnosticCategory::ShuddhaTable,
        kind: DiagnosticKind::Error,
        confidence,
        alternate_reasons: Vec::new(),
    });
    blocked_spans.insert(span);
    true
}

fn has_same_rewrite(diagnostics: &[Diagnostic], span: (usize, usize), correction: &str) -> bool {
    diagnostics
        .iter()
        .any(|d| d.span == span && d.correction == correction)
}

fn candidate_is_supported(candidate: &str) -> bool {
    let lex = kosha();
    lex.lookup(candidate).is_some() || lex.contains(candidate) || has_supported_analysis(candidate)
}

fn candidate_is_lexically_attested(candidate: &str) -> bool {
    let lex = kosha();
    lex.lookup(candidate).is_some() || lex.contains(candidate)
}

fn has_tatsam_padanta_halanta_restoration(token: &str) -> bool {
    if token.ends_with('्') {
        return false;
    }

    let restored = format!("{token}्");
    kosha().contains(&restored) && matches!(classify(&restored), Origin::Tatsam)
}

fn normalize_joined_word(candidate: &str) -> Option<String> {
    if let Some(base) = candidate.strip_suffix("संग") {
        return Some(format!("{base}सँग"));
    }
    if let Some(base) = candidate.strip_suffix("सङ") {
        return Some(format!("{base}सँग"));
    }
    None
}
