use varnavinyas_kosha::kosha;
use varnavinyas_kosha::part_of_speech::{is_conjunction, is_noun};
use varnavinyas_prakriya::DiagnosticKind;
use varnavinyas_shabda::has_supported_analysis;

use crate::diagnostic::Diagnostic;
use crate::tokenizer::AnalyzedToken;

#[derive(Debug, Clone, Copy)]
pub(super) struct SegInfo<'a> {
    pub(super) text: &'a str,
    pub(super) start: usize,
    pub(super) end: usize,
    pub(super) is_deva: bool,
    pub(super) is_num: bool,
    pub(super) gap_ws_after: bool,
    pub(super) gap_nl_after: bool,
}

pub(super) fn build_segments<'a>(text: &'a str, tokens: &'a [AnalyzedToken]) -> Vec<SegInfo<'a>> {
    let mut segments = Vec::with_capacity(tokens.len());
    for (idx, token) in tokens.iter().enumerate() {
        let seg_text = token.source_text(text);
        let (gap_ws_after, gap_nl_after) = if let Some(next) = tokens.get(idx + 1) {
            let gap = &text[token.end..next.start];
            if gap == " " {
                (true, false)
            } else {
                (
                    !gap.is_empty() && gap.chars().all(char::is_whitespace),
                    gap.as_bytes().contains(&b'\n'),
                )
            }
        } else {
            (false, false)
        };
        let (is_deva, is_num) = classify_segment(seg_text);
        segments.push(SegInfo {
            text: seg_text,
            start: token.start,
            end: token.end,
            is_deva,
            is_num,
            gap_ws_after,
            gap_nl_after,
        });
    }
    segments
}

#[inline]
fn classify_segment(s: &str) -> (bool, bool) {
    if s.is_empty() {
        return (false, false);
    }
    let mut all_num = true;
    for c in s.chars() {
        if !('\u{0900}'..='\u{097F}').contains(&c)
            || matches!(
                c,
                '।' | ',' | '.' | '!' | '?' | ';' | ':' | '“' | '”' | '‘' | '’'
            )
        {
            return (false, false);
        }
        if all_num && !c.is_numeric() {
            all_num = false;
        }
    }
    (true, all_num)
}

pub(super) const VIBHAKTI_TOKENS: &[&str] = &["ले", "लाई", "को", "बाट", "देखि", "मा", "का", "की"];
pub(super) const PRATYAYA_TOKENS: &[&str] = &["ज्यू"];
pub(super) const NAMAYOGI_TOKENS: &[&str] = &[
    "सँग",
    "तिर",
    "भन्दा",
    "भित्र",
    "प्रति",
    "अनुसार",
    "बाहेक",
    "अन्तर्गत",
    "बमोजिम",
    // PS-Saisanik 5(अ)(ख): घरसम्म; bare hosts join, case-bearing hosts do not.
    "सम्म",
];
pub(super) const PADABIYOG_VIBHAKTI_NAMAYOGI_SPLIT_TOKENS: &[&str] =
    &["अगाडि", "पछाडि", "माथि", "समेत", "भन्दा", "लागि", "निम्ति"];
pub(super) const COMPARISON_SPLIT_TOKENS: &[&str] = &[
    "जस्तो",
    "जस्ता",
    "जस्ती",
    "जस्तै",
    "जत्रो",
    "जत्रा",
    "जत्री",
    "जसरी",
];
pub(super) const NAMIK_KRIYA_SPLIT_TOKENS: &[&str] = &["पाउनु", "गर्नु", "पर्नु", "फाल्नु"];
// Semantic exclusion for name joining only. A member noun alone does not
// authorize splitting a compound; institutional_phrases owns that evidence.
pub(super) const INSTITUTIONAL_NAME_TAILS: &[&str] = &[
    "मन्त्रालय",
    "सरकार",
    "विभाग",
    "अधिकार",
    "समारोह",
    "व्यवस्था",
    "सेवा",
    "भवन",
];
pub(super) const TITLE_NAME_SPLIT_TOKENS: &[&str] =
    &["जिल्ला", "ताल", "नदी", "जाति", "समाज", "वर्ग", "धर्म", "महिना"];
pub(super) const EKARTHI_JOIN_RIGHT_TOKENS: &[&str] =
    &["मन्त्री", "कामना", "यात्रा", "पुर", "कोट", "विद्यालय"];
pub(super) const BOUND_ELEMENT_JOIN_RIGHT_TOKENS: &[&str] = &[
    "बद्ध",
    "पूर्वक",
    "मूलक",
    "परक",
    "जनक",
    "शील",
    "प्रद",
    "कारक",
    "कारी",
    "दायी",
    "रत",
];
pub(super) const MULTIWORD_SAMASA_FINAL_TOKENS: &[&str] =
    &["आयोग", "प्राधिकरण", "महासङ्घ", "प्रतिष्ठान"];
pub(super) const HYPHENATED_MULTIWORD_TAILS: &[(&str, &str, &str)] =
    &[("प्रज्ञा", "प्रतिष्ठान", "प्रज्ञा-प्रतिष्ठान")];

pub(super) fn has_outer_case_marker(word: &str) -> bool {
    // A noun headword such as काका or सीमा must not become case-bearing
    // merely because its final letters also spell a possible case marker.
    if candidate_is_name_like(word) {
        return false;
    }
    varnavinyas_shabda::best_analysis(word).is_some_and(|analysis| {
        analysis
            .suffix_segments
            .iter()
            .any(|suffix| suffix.kind == varnavinyas_shabda::AffixKind::CaseMarker)
    })
}

pub(super) fn split_compound_suffix<'a>(
    token: &'a str,
    suffix: &'a str,
) -> Option<(&'a str, &'a str)> {
    for trailing in std::iter::once("").chain(VIBHAKTI_TOKENS.iter().copied()) {
        let Some(core) = token.strip_suffix(trailing) else {
            continue;
        };
        let Some(left) = core.strip_suffix(suffix) else {
            continue;
        };
        if left.chars().count() < 2 {
            continue;
        }
        let right = &token[left.len()..];
        if right.is_empty() {
            continue;
        }
        return Some((left, right));
    }
    None
}

pub(super) fn split_exact_reduplication(token: &str) -> Option<(&str, &str)> {
    let char_count = token.chars().count();
    if char_count < 2 || char_count % 2 != 0 {
        return None;
    }

    let mid_char = char_count / 2;
    let mid_byte = token
        .char_indices()
        .nth(mid_char)
        .map(|(idx, _)| idx)
        .unwrap_or(token.len());
    let (left, right) = token.split_at(mid_byte);
    if left.is_empty() || right.is_empty() {
        return None;
    }
    Some((left, right))
}

pub(super) fn segment_multiword_samasa(token: &str, max_parts: usize) -> Option<Vec<String>> {
    const MAX_SAMASA_CHARS: usize = 64;
    if !MULTIWORD_SAMASA_FINAL_TOKENS
        .iter()
        .any(|tail| token.ends_with(tail) && token.len() > tail.len())
    {
        return None;
    }
    if token.chars().count() > MAX_SAMASA_CHARS {
        return None;
    }

    let boundaries: Vec<usize> = token.char_indices().map(|(idx, _)| idx).collect();
    let mut failed = vec![false; boundaries.len() * max_parts];

    fn recurse(
        token: &str,
        boundaries: &[usize],
        start_pos: usize,
        max_parts: usize,
        out: &mut Vec<String>,
        failed: &mut [bool],
    ) -> bool {
        if out.len() >= max_parts {
            return false;
        }
        let fail_idx = start_pos * max_parts + out.len();
        if failed[fail_idx] {
            return false;
        }
        let start = boundaries[start_pos];
        let lex = kosha();

        for pos in ((start_pos + 1)..boundaries.len()).rev() {
            let idx = boundaries[pos];
            let part = &token[start..idx];
            let part_chars = pos - start_pos;
            if !(2..=24).contains(&part_chars)
                || varnavinyas_akshar::split_aksharas(part).len() < 2
                || lex
                    .lookup(part)
                    .is_some_and(|e| e.pos.starts_with("उपसर्ग"))
            {
                continue;
            }
            if !candidate_is_supported(part) && !candidate_is_name_like(part) {
                continue;
            }

            out.push(part.to_string());
            if recurse(token, boundaries, pos, max_parts, out, failed) {
                return true;
            }
            out.pop();
        }

        let tail = &token[start..];
        let tail_chars = boundaries.len() - start_pos;
        if tail_chars >= 2
            && MULTIWORD_SAMASA_FINAL_TOKENS.contains(&tail)
            && varnavinyas_akshar::split_aksharas(tail).len() >= 2
            && !lex
                .lookup(tail)
                .is_some_and(|e| e.pos.starts_with("उपसर्ग"))
            && (candidate_is_supported(tail) || candidate_is_name_like(tail))
        {
            out.push(tail.to_string());
            if out.len() >= 3 {
                return true;
            }
            out.pop();
        }

        failed[fail_idx] = true;
        false
    }

    let mut parts = Vec::new();
    if recurse(token, &boundaries, 0, max_parts, &mut parts, &mut failed) {
        Some(parts)
    } else {
        None
    }
}

pub(super) fn render_multiword_samasa(parts: &[String]) -> String {
    if parts.len() >= 2 {
        let last_idx = parts.len() - 1;
        for &(left, right, rendered) in HYPHENATED_MULTIWORD_TAILS {
            if parts[last_idx - 1] == left && parts[last_idx] == right {
                let mut rendered_parts = parts[..last_idx - 1].to_vec();
                rendered_parts.push(rendered.to_string());
                return rendered_parts.join(" ");
            }
        }
    }

    parts.join(" ")
}

pub(super) fn normalize_joined_word(word: &str) -> Option<String> {
    if let Some(diag) = super::super::check_word(word) {
        if !matches!(diag.kind, DiagnosticKind::Ambiguous) {
            return Some(diag.correction);
        }
    }

    if let Some(candidate) = normalize_namayogi_variant(word) {
        return Some(candidate);
    }

    let lex = kosha();
    if lex.lookup(word).is_some() || lex.contains(word) || has_supported_analysis(word) {
        return Some(word.to_string());
    }

    None
}

pub(super) fn normalize_namayogi_variant(word: &str) -> Option<String> {
    const VARIANTS: &[(&str, &str)] = &[("संग", "सँग"), ("सङ", "सँग")];

    let lex = kosha();
    for &(prefix, canonical) in VARIANTS {
        let Some(rest) = word.strip_prefix(prefix) else {
            continue;
        };

        let candidate = format!("{canonical}{rest}");
        if candidate == word {
            continue;
        }

        if lex.lookup(&candidate).is_some()
            || lex.contains(&candidate)
            || has_supported_analysis(&candidate)
        {
            return Some(candidate);
        }
    }

    None
}

pub(super) fn candidate_is_supported(candidate: &str) -> bool {
    let lex = kosha();
    lex.lookup(candidate).is_some() || lex.contains(candidate) || has_supported_analysis(candidate)
}

pub(super) fn candidate_is_authoritative_headword(candidate: &str) -> bool {
    kosha().lookup(candidate).is_some()
}

pub(super) fn candidate_can_host_namayogi(candidate: &str) -> bool {
    kosha().lookup(candidate).is_some_and(|entry| {
        !is_conjunction(entry.pos)
            && !entry.pos.contains("निपात")
            && !entry.pos.contains("विस्मयादिबोधक")
            && !entry.pos.starts_with("उपसर्ग")
    })
}

pub(super) fn candidate_is_conjunction(candidate: &str) -> bool {
    kosha()
        .lookup(candidate)
        .is_some_and(|entry| is_conjunction(entry.pos))
}

pub(super) fn candidate_is_name_like(candidate: &str) -> bool {
    let lex = kosha();
    let Some(entry) = lex.lookup(candidate) else {
        return false;
    };

    is_noun(entry.pos)
}

pub(super) fn plausible_vibhakti_attached_left(candidate: &str) -> bool {
    if candidate_is_name_like(candidate) {
        return false;
    }
    for &suffix in VIBHAKTI_TOKENS {
        let Some(base) = candidate.strip_suffix(suffix) else {
            continue;
        };
        if base.chars().count() < 1 {
            continue;
        }
        let normalized_base = normalize_joined_word(base).unwrap_or_else(|| base.to_string());
        if candidate_is_supported(&normalized_base) {
            return true;
        }
    }

    false
}

pub(super) fn candidate_supports_sarthak_dwitva_base(
    candidate: &str,
    normalized_candidate: &str,
) -> bool {
    if candidate_is_supported(candidate) || candidate_is_supported(normalized_candidate) {
        return true;
    }

    let lex = kosha();
    if let Some(stem) = candidate.strip_suffix("यो") {
        return has_known_infinitive_candidate(stem, lex);
    }

    false
}

pub(super) fn has_known_infinitive_candidate(stem: &str, lex: &varnavinyas_kosha::Kosha) -> bool {
    let mut candidates = Vec::new();

    if stem.ends_with('्') {
        candidates.push(format!("{stem}नु"));
    } else {
        candidates.push(format!("{stem}नु"));
        candidates.push(format!("{stem}्नु"));
    }

    if stem.ends_with('ा') {
        candidates.push(format!("{stem}उनु"));
        candidates.push(format!("{stem}इनु"));
    }

    candidates
        .into_iter()
        .any(|candidate| lex.lookup(&candidate).is_some() || lex.contains(&candidate))
}

pub(super) fn left_supports_pratyaya_join(left: &str) -> bool {
    let lex = kosha();
    lex.lookup(left).is_some() || lex.contains(left)
}

pub(super) fn starts_with_namayogi(form: &str) -> bool {
    NAMAYOGI_TOKENS.iter().any(|token| form.starts_with(token))
}

pub(super) fn has_same_rewrite(
    diagnostics: &[Diagnostic],
    span: (usize, usize),
    correction: &str,
) -> bool {
    diagnostics
        .iter()
        .any(|d| d.span == span && d.correction == correction)
}
