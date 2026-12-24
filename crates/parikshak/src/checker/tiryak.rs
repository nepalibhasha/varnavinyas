use rustc_hash::FxHashSet;

use varnavinyas_kosha::part_of_speech::{is_noun, is_pronoun, is_verb};
use varnavinyas_kosha::{Kosha, kosha};
use varnavinyas_prakriya::{DiagnosticKind, Rule};
use varnavinyas_shabda::has_supported_analysis;

use crate::diagnostic::{Diagnostic, DiagnosticCategory};
use crate::tokenizer::{AnalyzedToken, analyze_single_token, lazy_analyzed_surface};

use super::arbitration::overlaps_existing_span;

const RULE_CODE_KA: &str = "PS-Saisanik-7(क)-तिर्यक्";
const RULE_CODE_KHA: &str = "PS-Saisanik-7(ख)-तिर्यक्";
const RULE_CODE_GA: &str = "PS-Saisanik-7(ग)-तिर्यक्";

const TIRYAK_CASE_SUFFIXES: &[&str] = &["ले", "मा", "लाई", "बाट", "देखि", "सँग", "का", "की", "को"];

const SUBRULE_KHA_PRONOUN_STEMS: &[(&str, &str)] = &[
    ("यो", "यस"),
    ("त्यो", "त्यस"),
    ("ऊ", "उस"),
    ("यी", "यिन"),
    ("ती", "तिन"),
];

const SUBRULE_KHA_SURFACE_CORRECTIONS: &[(&str, &str)] =
    &[("मले", "मैले"), ("तँले", "तैँले"), ("तैले", "तैँले")];

const SUBRULE_KHA_SPLIT_SURFACE_CORRECTIONS: &[(&str, &str, &str)] =
    &[("म", "ले", "मैले"), ("तँ", "ले", "तैँले"), ("तै", "ले", "तैँले")];

const SUBRULE_GA_DETERMINERS: &[(&str, &str)] = &[
    ("यो", "यस"),
    ("त्यो", "त्यस"),
    ("मेरो", "मेरा"),
    ("हाम्रो", "हाम्रा"),
    ("तेरो", "तेरा"),
    ("तिम्रो", "तिम्रा"),
    ("उसको", "उसका"),
    ("उनको", "उनका"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TiryakSubrule {
    Ka,
    Kha,
    Ga,
}

impl TiryakSubrule {
    fn rule(self) -> Rule {
        match self {
            Self::Ka => Rule::Vyakaran(RULE_CODE_KA),
            Self::Kha => Rule::Vyakaran(RULE_CODE_KHA),
            Self::Ga => Rule::Vyakaran(RULE_CODE_GA),
        }
    }

    fn explanation(self) -> &'static str {
        match self {
            Self::Ka => {
                "शैक्षणिक व्याकरण ७(क): एको, नु अन्त्यमा आउने कृदन्त शब्दका पछाडि ले, मा विभक्ति लाग्दा तिर्यक् रूपको प्रयोग हुन्छ ।"
            }
            Self::Kha => "शैक्षणिक व्याकरण ७(ख): विभक्तियुक्त सर्वनाम तिर्यक् रूपमा प्रयुक्त हुन्छन् ।",
            Self::Ga => {
                "शैक्षणिक व्याकरण ७(ग): विशेषण (भेदक) का रूपमा सर्वनाम आउँदा विशेष्यमा विभक्ति भए विशेषण (सर्वनाम) पनि तिर्यक् रूपमा लेखिन्छन् ।"
            }
        }
    }

    fn confidence(self) -> f32 {
        match self {
            Self::Ka => 0.94,
            Self::Kha => 0.93,
            Self::Ga => 0.9,
        }
    }
}

#[derive(Debug, Clone)]
struct TiryakCandidate {
    span: (usize, usize),
    incorrect: String,
    correction: String,
    subrule: TiryakSubrule,
}

impl TiryakCandidate {
    fn into_diagnostic(self) -> Diagnostic {
        Diagnostic {
            evidence: crate::DiagnosticEvidence::Exact,
            span: self.span,
            incorrect: self.incorrect,
            correction: self.correction,
            rule: self.subrule.rule(),
            explanation: self.subrule.explanation().to_string(),
            category: DiagnosticCategory::ShuddhaTable,
            kind: DiagnosticKind::Error,
            confidence: self.subrule.confidence(),
            alternate_reasons: Vec::new(),
        }
    }
}

#[inline]
fn is_potential_tiryak_joined(word: &str) -> bool {
    if SUBRULE_KHA_SURFACE_CORRECTIONS
        .iter()
        .any(|(incorrect, _)| *incorrect == word)
    {
        return true;
    }
    if let Some(stem) = word.strip_suffix("ले").or_else(|| word.strip_suffix("मा")) {
        if stem.ends_with("एको") || stem.ends_with("नु") {
            return true;
        }
    }
    TIRYAK_CASE_SUFFIXES.iter().any(|&sfx| {
        word.strip_suffix(sfx)
            .is_some_and(|stem| matches!(stem, "यो" | "त्यो" | "ऊ" | "यी" | "ती"))
    })
}

pub(crate) fn check_word_tiryak(word: &str) -> Option<Diagnostic> {
    if !is_potential_tiryak_joined(word) {
        return None;
    }
    let (subrule, correction) = classify_joined_surface(word)?;
    Some(
        TiryakCandidate {
            span: (0, word.len()),
            incorrect: word.to_string(),
            correction,
            subrule,
        }
        .into_diagnostic(),
    )
}

pub(crate) fn add_tiryak_diagnostics(
    text: &str,
    tokens: &[AnalyzedToken],
    analyzed: bool,
    blocked_spans: &mut FxHashSet<(usize, usize)>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let lex = kosha();
    for token in tokens {
        let Some(candidate) = analyze_joined_token(text, token, analyzed, lex) else {
            continue;
        };
        let span = candidate.span;
        if blocked_spans.contains(&span) || overlaps_existing_span(diagnostics, span) {
            continue;
        }
        diagnostics.push(candidate.into_diagnostic());
        blocked_spans.insert(span);
    }

    for window in tokens.windows(2) {
        if let Some(candidate) = analyze_split_pair(text, &window[0], &window[1], analyzed, lex) {
            let span = candidate.span;
            if blocked_spans.contains(&span) || overlaps_existing_span(diagnostics, span) {
                continue;
            }
            diagnostics.push(candidate.into_diagnostic());
            blocked_spans.insert(span);
            continue;
        }

        if let Some(candidate) =
            analyze_determiner_context(text, &window[0], &window[1], analyzed, lex)
        {
            let span = candidate.span;
            if blocked_spans.contains(&span) || overlaps_existing_span(diagnostics, span) {
                continue;
            }
            diagnostics.push(candidate.into_diagnostic());
            blocked_spans.insert(span);
        }
    }
}

fn analyze_joined_token(
    text: &str,
    token: &AnalyzedToken,
    analyzed: bool,
    lex: &Kosha,
) -> Option<TiryakCandidate> {
    let src = &text[token.start..token.end];
    if !is_potential_tiryak_joined(src) && analyzed {
        let surface = token.surface();
        let (subrule, correction) = classify_joined_surface(surface.as_ref())?;
        return Some(TiryakCandidate {
            span: (token.start, token.end),
            incorrect: src.to_string(),
            correction,
            subrule,
        });
    }
    if !is_potential_tiryak_joined(src) {
        return None;
    }
    let surface = if analyzed {
        token.surface()
    } else {
        lazy_analyzed_surface(src, lex)
    };
    let (subrule, correction) = classify_joined_surface(surface.as_ref())?;
    Some(TiryakCandidate {
        span: (token.start, token.end),
        incorrect: src.to_string(),
        correction,
        subrule,
    })
}

fn analyze_split_pair(
    text: &str,
    left: &AnalyzedToken,
    right: &AnalyzedToken,
    analyzed: bool,
    lex: &Kosha,
) -> Option<TiryakCandidate> {
    let right_src = &text[right.start..right.end];
    if !analyzed && !TIRYAK_CASE_SUFFIXES.contains(&right_src) {
        return None;
    }
    if analyzed && !TIRYAK_CASE_SUFFIXES.iter().any(|&sfx| right.eq_str(sfx)) {
        return None;
    }
    let left_surface = if analyzed {
        left.surface()
    } else {
        lazy_analyzed_surface(&text[left.start..left.end], lex)
    };
    let right_surface = if analyzed {
        right.surface()
    } else {
        lazy_analyzed_surface(right_src, lex)
    };
    let (subrule, correction) = classify_split_pair(left_surface.as_ref(), right_surface.as_ref())?;
    Some(TiryakCandidate {
        span: (left.start, right.end),
        incorrect: text[left.start..right.end].to_string(),
        correction,
        subrule,
    })
}

fn analyze_determiner_context(
    text: &str,
    left: &AnalyzedToken,
    right: &AnalyzedToken,
    analyzed: bool,
    lex: &Kosha,
) -> Option<TiryakCandidate> {
    let left_src = &text[left.start..left.end];
    if !analyzed
        && !SUBRULE_GA_DETERMINERS
            .iter()
            .any(|(bare, _)| *bare == left_src)
    {
        return None;
    }
    let left_surface = if analyzed {
        left.surface()
    } else {
        lazy_analyzed_surface(left_src, lex)
    };
    let correction = SUBRULE_GA_DETERMINERS
        .iter()
        .find_map(|(bare, oblique)| (*bare == left_surface.as_ref()).then_some(*oblique))?;

    if correction == left_surface.as_ref() {
        return None;
    }

    let is_nounish = if analyzed {
        is_inflected_nounish_token(right)
    } else {
        let right_analyzed =
            analyze_single_token(&text[right.start..right.end], right.start, right.end, lex);
        is_inflected_nounish_token(&right_analyzed)
    };
    if !is_nounish {
        return None;
    }

    Some(TiryakCandidate {
        span: (left.start, left.end),
        incorrect: left_src.to_string(),
        correction: correction.to_string(),
        subrule: TiryakSubrule::Ga,
    })
}

fn classify_joined_surface(surface: &str) -> Option<(TiryakSubrule, String)> {
    if let Some(correction) = subrule_kha_surface_correction(surface) {
        return Some((TiryakSubrule::Kha, correction));
    }

    if let Some(correction) = subrule_ka_joined_correction(surface) {
        return Some((TiryakSubrule::Ka, correction));
    }

    if let Some(correction) = subrule_kha_joined_correction(surface) {
        return Some((TiryakSubrule::Kha, correction));
    }

    None
}

fn classify_split_pair(left_surface: &str, right_surface: &str) -> Option<(TiryakSubrule, String)> {
    if let Some(correction) = subrule_kha_split_surface_correction(left_surface, right_surface) {
        return Some((TiryakSubrule::Kha, correction));
    }

    if let Some(correction) = subrule_ka_pair_correction(left_surface, right_surface) {
        return Some((TiryakSubrule::Ka, correction));
    }

    if let Some(correction) = subrule_kha_pair_correction(left_surface, right_surface) {
        return Some((TiryakSubrule::Kha, correction));
    }

    None
}

fn subrule_kha_split_surface_correction(left_surface: &str, right_surface: &str) -> Option<String> {
    SUBRULE_KHA_SPLIT_SURFACE_CORRECTIONS.iter().find_map(
        |(incorrect_left, incorrect_right, correct)| {
            (*incorrect_left == left_surface && *incorrect_right == right_surface)
                .then_some((*correct).to_string())
        },
    )
}

fn subrule_ka_pair_correction(left_surface: &str, right_surface: &str) -> Option<String> {
    subrule_ka_stem_and_suffix(left_surface, right_surface)
}

fn subrule_ka_joined_correction(surface: &str) -> Option<String> {
    let suffix = if surface.ends_with("ले") {
        "ले"
    } else if surface.ends_with("मा") {
        "मा"
    } else {
        return None;
    };
    if kosha().lookup(surface).is_some() {
        return None;
    }
    let stem = surface.strip_suffix(suffix)?;
    subrule_ka_stem_and_suffix(stem, suffix)
}

fn is_verb_nu_headword(word: &str, lex: &Kosha) -> bool {
    lex.lookup(word)
        .is_some_and(|e| is_verb(e.pos) || (word.ends_with("नु") && e.pos.contains("टुक्का")))
}

fn is_verbal_nu_stem(stem: &str, lex: &Kosha) -> bool {
    if stem == "नु" || stem.chars().count() < 3 {
        return false;
    }
    if lex.lookup(stem).is_some() {
        return is_verb_nu_headword(stem, lex);
    }
    if stem
        .strip_prefix('न')
        .is_some_and(|pos| is_verb_nu_headword(pos, lex))
    {
        return true;
    }
    let derived = varnavinyas_prakriya::derive(stem);
    !derived.is_correct && is_verb_nu_headword(&derived.output, lex)
}

fn is_verbal_eko_stem(stem: &str, lex: &Kosha) -> bool {
    let Some(root) = stem.strip_suffix("एको") else {
        return false;
    };
    if root.is_empty() {
        return false;
    }
    if lex
        .lookup(stem)
        .is_some_and(|entry| is_noun(entry.pos) && !is_verb(entry.pos))
    {
        return false;
    }
    if lex.lookup(stem).is_some()
        || lex.contains(stem)
        || stem
            .strip_prefix('न')
            .is_some_and(|pos| lex.lookup(pos).is_some() || lex.contains(pos))
    {
        return true;
    }

    let mut buf = String::with_capacity(root.len() + 9);
    buf.push_str(root);
    for tail in ["नु", "्नु", "उनु"] {
        buf.truncate(root.len());
        buf.push_str(tail);
        if is_verbal_nu_stem(&buf, lex) {
            return true;
        }
    }
    if let Some(r) = root.strip_suffix('इ') {
        buf.clear();
        buf.push_str(r);
        buf.push_str("इनु");
        if is_verbal_nu_stem(&buf, lex) {
            return true;
        }
    }
    if let Some(r) = root.strip_suffix('ि') {
        buf.clear();
        buf.push_str(r);
        buf.push_str("िनु");
        if is_verbal_nu_stem(&buf, lex) {
            return true;
        }
    }
    false
}

fn subrule_ka_stem_and_suffix(stem: &str, suffix: &str) -> Option<String> {
    if !matches!(suffix, "ले" | "मा") {
        return None;
    }

    let lex = kosha();
    if let Some(base) = stem.strip_suffix("ो") {
        if stem.ends_with("एको") && is_verbal_eko_stem(stem, lex) {
            return Some(format!("{base}ा{suffix}"));
        }
    }

    if let Some(base) = stem.strip_suffix("ु") {
        if stem.ends_with("नु") && is_verbal_nu_stem(stem, lex) {
            return Some(format!("{base}ा{suffix}"));
        }
    }

    None
}

fn subrule_kha_pair_correction(left_surface: &str, right_surface: &str) -> Option<String> {
    subrule_kha_stem_and_suffix(left_surface, right_surface)
}

fn subrule_kha_joined_correction(surface: &str) -> Option<String> {
    for &suffix in TIRYAK_CASE_SUFFIXES {
        if let Some(stem) = surface.strip_suffix(suffix) {
            if let Some(correction) = subrule_kha_stem_and_suffix(stem, suffix) {
                return Some(correction);
            }
        }
    }
    None
}

fn subrule_kha_stem_and_suffix(stem: &str, suffix: &str) -> Option<String> {
    if !TIRYAK_CASE_SUFFIXES.contains(&suffix) {
        return None;
    }

    let mapped = SUBRULE_KHA_PRONOUN_STEMS
        .iter()
        .find_map(|(bare, oblique)| (*bare == stem).then_some(*oblique))?;
    let candidate = format!("{mapped}{suffix}");
    if candidate_is_supported(&candidate) {
        Some(candidate)
    } else {
        None
    }
}

fn subrule_kha_surface_correction(surface: &str) -> Option<String> {
    SUBRULE_KHA_SURFACE_CORRECTIONS
        .iter()
        .find_map(|(incorrect, correct)| (*incorrect == surface).then_some((*correct).to_string()))
}

fn candidate_is_supported(candidate: &str) -> bool {
    let lex = kosha();
    lex.lookup(candidate).is_some() || lex.contains(candidate) || has_supported_analysis(candidate)
}

fn is_inflected_nounish_token(token: &AnalyzedToken) -> bool {
    if token.suffix.is_none() {
        return false;
    }

    let surface = token.surface();
    let lex = kosha();

    let stem_entry = lex.lookup(&token.stem);
    let full_entry = lex.lookup(surface.as_ref());
    let stem_pos = stem_entry.map(|entry| entry.pos);
    let full_pos = full_entry.map(|entry| entry.pos);

    is_nounish_pos(stem_pos)
        || is_nounish_pos(full_pos)
        || stem_entry.is_some()
        || full_entry.is_some()
        || lex.contains(&token.stem)
        || lex.contains(&surface)
}

fn is_nounish_pos(pos: Option<&str>) -> bool {
    let Some(pos) = pos else {
        return false;
    };

    is_noun(pos) || is_pronoun(pos)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tokenizer::tokenize_analyzed;

    #[test]
    fn joined_participle_tiryak_correction_applies() {
        let lex = kosha();
        let token = tokenize_analyzed("भएकोमा").into_iter().next().unwrap();
        let analysis = analyze_joined_token("भएकोमा", &token, true, lex).unwrap();
        assert_eq!(analysis.subrule, TiryakSubrule::Ka);
        assert_eq!(analysis.correction, "भएकामा");
    }

    #[test]
    fn infinitive_tiryak_correction_applies() {
        let lex = kosha();
        let token = tokenize_analyzed("गर्नुले").into_iter().next().unwrap();
        let analysis = analyze_joined_token("गर्नुले", &token, true, lex).unwrap();
        assert_eq!(analysis.subrule, TiryakSubrule::Ka);
        assert_eq!(analysis.correction, "गर्नाले");
    }

    #[test]
    fn direct_pronoun_case_tiryak_correction_applies() {
        let lex = kosha();
        let token = tokenize_analyzed("योले").into_iter().next().unwrap();
        let analysis = analyze_joined_token("योले", &token, true, lex).unwrap();
        assert_eq!(analysis.subrule, TiryakSubrule::Kha);
        assert_eq!(analysis.correction, "यसले");
    }

    #[test]
    fn expanded_pronoun_surface_correction_applies() {
        let lex = kosha();
        let token = tokenize_analyzed("मले").into_iter().next().unwrap();
        let analysis = analyze_joined_token("मले", &token, true, lex).unwrap();
        assert_eq!(analysis.subrule, TiryakSubrule::Kha);
        assert_eq!(analysis.correction, "मैले");
    }

    #[test]
    fn split_pronoun_surface_correction_applies() {
        let lex = kosha();
        let text = "म ले";
        let tokens = tokenize_analyzed(text);
        let analysis = analyze_split_pair(text, &tokens[0], &tokens[1], true, lex).unwrap();
        assert_eq!(analysis.subrule, TiryakSubrule::Kha);
        assert_eq!(analysis.correction, "मैले");
    }

    #[test]
    fn determiner_oblique_correction_requires_nounish_inflected_head() {
        let lex = kosha();
        let text = "यो प्रसारणका";
        let tokens = tokenize_analyzed(text);
        let analysis = analyze_determiner_context(text, &tokens[0], &tokens[1], true, lex).unwrap();
        assert_eq!(analysis.subrule, TiryakSubrule::Ga);
        assert_eq!(analysis.incorrect, "यो");
        assert_eq!(analysis.correction, "यस");
    }

    #[test]
    fn bare_next_word_does_not_trigger_subrule_ga() {
        let lex = kosha();
        let text = "यो प्रसारण";
        let tokens = tokenize_analyzed(text);
        assert!(analyze_determiner_context(text, &tokens[0], &tokens[1], true, lex).is_none());
    }

    #[test]
    fn subrule_ka_ignores_non_verb_nouns_and_preserves_verbal_forms() {
        let lex = kosha();
        for non_verb in [
            "भानुमा",
            "धेनुमा",
            "नुमा",
            "कानुले",
            "आदिमनुले",
            "मनुमा",
            "अँगेनुमा",
            "अचानुमा",
            "एकोमा",
        ] {
            let token = tokenize_analyzed(non_verb).into_iter().next().unwrap();
            assert!(
                analyze_joined_token(non_verb, &token, true, lex).is_none(),
                "{non_verb} must not trigger तिर्यक्"
            );
        }

        for pair_text in ["भानु मा", "धेनु ले"] {
            let tokens = tokenize_analyzed(pair_text);
            assert!(
                analyze_split_pair(pair_text, &tokens[0], &tokens[1], true, lex).is_none(),
                "{pair_text} must not trigger तिर्यक्"
            );
        }

        for (wrong, expected) in [
            ("भएकोमा", "भएकामा"),
            ("नभएकोमा", "नभएकामा"),
            ("गर्नुले", "गर्नाले"),
            ("गर्नुमा", "गर्नामा"),
            ("नगर्नुले", "नगर्नाले"),
            ("स्वीकार्नुमा", "स्वीकार्नामा"),
            ("स्विकार्नुमा", "स्विकार्नामा"),
            ("आइपुग्नुमा", "आइपुग्नामा"),
            ("गरिएकोमा", "गरिएकामा"),
            ("खाएकोले", "खाएकाले"),
        ] {
            let token = tokenize_analyzed(wrong).into_iter().next().unwrap();
            let analysis = analyze_joined_token(wrong, &token, true, lex)
                .unwrap_or_else(|| panic!("Expected तिर्यक् for {wrong}"));
            assert_eq!(analysis.subrule, TiryakSubrule::Ka);
            assert_eq!(analysis.correction, expected, "{wrong}");
        }
    }
}
