use std::collections::HashSet;

use varnavinyas_kosha::kosha;
use varnavinyas_prakriya::DiagnosticKind;
use varnavinyas_prakriya::Rule;
use varnavinyas_shabda::tables::{CASE_MARKERS, PLURAL_MARKERS};
use varnavinyas_shabda::{
    AffixAnalysis, AffixKind, StemSupport, analyze_affixes, has_supported_analysis,
};

use crate::diagnostic::{Diagnostic, DiagnosticCategory, DiagnosticEvidence, DiagnosticReason};
use crate::tokenizer::{
    AnalyzedToken, best_supported_detachment, detachment_candidates,
    should_prefer_whole_word_over_short_nipat_split, tokenize_analyzed,
};

mod arbitration;
mod common;
mod context;
#[cfg(feature = "grammar-pass")]
mod grammar;
mod halanta_joiner;
mod institutional_phrases;
mod orthography_variants;
mod padayog;
mod padayog_rules;
mod particles;
mod punctuation;
mod style_variants;
mod tiryak;
mod title_name_phrases;
mod word_level;

use arbitration::{DiagnosticPass, PassCollector};
use context::{add_context_diagnostics, resolve_competing_readings};
#[cfg(feature = "grammar-pass")]
use grammar::add_grammar_diagnostics;
use halanta_joiner::add_halanta_joiner_suggestions;
use orthography_variants::ACCEPTED_ORTHOGRAPHIC_VARIANTS;
use padayog::{add_generalized_padayog_padabiyog_diagnostics, add_padayog_padabiyog_diagnostics};
use particles::command_before_particles;
use punctuation::punctuation_diagnostics;
use style_variants::add_style_variant_diagnostics;
use tiryak::{add_tiryak_diagnostics, check_word_tiryak};
use word_level::{check_nominal_u_stem, check_word_impl, check_word_rules};

/// Runtime options for `check_text_with_options`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PunctuationMode {
    #[default]
    Strict,
    NormalizedEditorial,
}

/// How prescriptive orthographic variants should be classified.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OrthographyMode {
    /// Academy-prescriptive forms are hard errors.
    #[default]
    AcademyStrict,
    /// Reviewed common forms are accepted as editorial variants.
    CommonEditorial,
}

/// Runtime options for `check_text_with_options`.
#[derive(Debug, Clone, Copy, Default)]
pub struct CheckOptions {
    /// Enable optional grammar-aware heuristics.
    ///
    /// This only has effect when compiled with the `grammar-pass` feature.
    pub grammar: bool,
    /// How reviewed common-vs-strict orthographic variants should be classified.
    pub orthography_mode: OrthographyMode,
    /// How Section 5 punctuation diagnostics should be classified.
    pub punctuation_mode: PunctuationMode,
    /// Debug-only: include heuristic diagnostics that do not change text.
    pub include_noop_heuristics: bool,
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
pub fn check_word(word: &str) -> Option<Diagnostic> {
    check_word_with_options(word, CheckOptions::default())
}

/// Check a single word with runtime options.
pub fn check_word_with_options(word: &str, options: CheckOptions) -> Option<Diagnostic> {
    check_word_tagged(word, options).map(|(diag, _)| diag)
}

fn check_word_tagged(word: &str, options: CheckOptions) -> Option<(Diagnostic, DiagnosticPass)> {
    const MAX_CHECK_WORD_CHARS: usize = 128;
    if word.is_empty() || word.chars().count() > MAX_CHECK_WORD_CHARS {
        return None;
    }

    // Every check, including the mode policy, compares the lookup form. Put
    // the writer's ZWNJ/ZWJ back only once the result is settled.
    let lookup = varnavinyas_akshar::orthographic_lookup_form(word);
    let (diag, pass) = check_word_raw(&lookup)?;
    let mut diag = apply_orthography_mode(diag, options.orthography_mode);
    if matches!(lookup, std::borrow::Cow::Owned(_)) {
        let restore = |text: &str| varnavinyas_akshar::restore_shaping_controls(word, text);
        diag.span = (0, word.len());
        diag.incorrect = word.to_string();
        diag.correction = restore(&diag.correction);
        for reason in &mut diag.alternate_reasons {
            reason.correction = reason.correction.as_deref().map(restore);
        }
    }
    Some((diag, pass))
}

fn check_word_raw(word: &str) -> Option<(Diagnostic, DiagnosticPass)> {
    if matches!(word, "नं" | "भाको" | "नभाको") {
        return None;
    }

    if let Some(diag) = check_word_tiryak(word) {
        return Some((diag, DiagnosticPass::Tiryak));
    }

    let lex = kosha();
    if lex.lookup(word).is_some() {
        return check_word_impl(word).map(|diag| (diag, DiagnosticPass::Word));
    }

    // In खोजिरहेको, -को belongs to the progressive participle, not a
    // detachable genitive. Recognize the whole form before guessed detachment,
    // while retaining rule-backed spelling corrections ahead of acceptance.
    if varnavinyas_shabda::has_supported_progressive_form(word) {
        return check_word_rules(word).map(|diag| (diag, DiagnosticPass::Word));
    }

    if let Some(diag) = check_inflected_competing_spelling(word, lex) {
        return Some((diag, DiagnosticPass::Word));
    }

    // Explicit Section 4 / whole-word shuddha-table entries, or unattested
    // tokens that a rule corrects directly to an attested headword (e.g.
    // पुस्तीका -> पुस्तिका, पत्रीका -> पत्रिका), take precedence over
    // inflectional analysis of the unstripped token.
    if let Some(diag) = check_word_rules(word).filter(|d| {
        d.category == DiagnosticCategory::ShuddhaTable
            || (!lex.contains(word)
                && lex.lookup(&d.correction).is_some()
                && lex.is_correction_target(&d.correction))
    }) {
        return Some((diag, DiagnosticPass::Word));
    }

    // Settle the word on the command's own spelling. Otherwise a whole-word
    // rule below could rewrite the particle instead (पठाऊपनि -> पठाऊपनी).
    if let Some(command) = command_before_particles(word) {
        return check_word_rules(command).map(|diag| {
            let diag = reattach_detached_diagnostic(diag, word, &word[command.len()..]);
            (diag, DiagnosticPass::Word)
        });
    }

    if let Some(diag) = check_inflected_nominal_u(word, lex) {
        return Some((diag, DiagnosticPass::Word));
    }

    match resolve_inflected_word(word, lex) {
        InflectedResolution::Diagnostic(diag) => return Some((diag, DiagnosticPass::Word)),
        InflectedResolution::CleanHeadwordInflection => return None,
        InflectedResolution::NoMatch => {}
    }

    if lex.contains(word) {
        return check_word_impl(word).map(|diag| (diag, DiagnosticPass::Word));
    }

    // A safe whole-word correction beats guessed suffix detachment. Do not
    // promote an unsupported rewrite (e.g. रामकोपनि -> रामकोपनी) over an
    // independently supported case-marker/particle stack.
    if let Some(diag) =
        check_word_rules(word).filter(|diag| lex.is_correction_target(&diag.correction))
    {
        return Some((diag, DiagnosticPass::Word));
    }

    if let Some((stem, detached)) = best_supported_detachment(word, lex) {
        if should_prefer_whole_word_over_short_nipat_split(&stem, &detached, lex) {
            return check_word_impl(word).map(|diag| (diag, DiagnosticPass::Word));
        }
        if let Some(diag) =
            check_word_impl(&stem).filter(|diag| !inflects_a_command(diag, &detached))
        {
            return Some((
                reattach_detached_diagnostic(diag, word, &detached),
                DiagnosticPass::Word,
            ));
        }
    }

    let mut ambiguous_fallback = None;
    for (stem, detached) in detachment_candidates(word, lex) {
        if should_prefer_whole_word_over_short_nipat_split(&stem, &detached, lex) {
            return check_word_impl(word).map(|diag| (diag, DiagnosticPass::Word));
        }
        let Some(diag) = check_word_impl(&stem).filter(|diag| !inflects_a_command(diag, &detached))
        else {
            continue;
        };
        let candidate = format!("{}{}", diag.correction, detached);
        if !(lex.contains(&candidate)
            || lex.lookup(&candidate).is_some()
            || has_supported_analysis(&candidate))
        {
            continue;
        }
        let reattached = reattach_detached_diagnostic(diag, word, &detached);
        if !matches!(reattached.kind, DiagnosticKind::Ambiguous) {
            return Some((reattached, DiagnosticPass::Word));
        }
        if ambiguous_fallback.is_none() {
            ambiguous_fallback = Some((reattached, DiagnosticPass::Word));
        }
    }
    if let Some(fallback) = ambiguous_fallback {
        return Some(fallback);
    }

    check_word_impl(word).map(|diag| (diag, DiagnosticPass::Word))
}

enum InflectedResolution {
    Diagnostic(Diagnostic),
    CleanHeadwordInflection,
    NoMatch,
}

fn is_inflectional_suffix_stack(analysis: &AffixAnalysis) -> bool {
    !analysis.suffix_segments.is_empty()
        && analysis.suffix_segments.iter().all(|seg| {
            matches!(
                seg.kind,
                AffixKind::CaseMarker
                    | AffixKind::PluralMarker
                    | AffixKind::Postposition
                    | AffixKind::ComparisonMarker
            )
        })
}

fn starts_with_nominal_ending(detached: &str) -> bool {
    CASE_MARKERS
        .iter()
        .chain(PLURAL_MARKERS)
        .any(|ending| detached.starts_with(ending))
}

/// Whether a stem correction would attach हरू or a case ending to a command,
/// as in गाउको -> गाऊको.
fn inflects_a_command(stem: &Diagnostic, detached: &str) -> bool {
    starts_with_nominal_ending(detached)
        && varnavinyas_prakriya::is_supported_uu_command(&stem.correction)
}

/// Commands never take हरू or a case ending, so घेराऊको can only be the noun
/// घेराउ even though bare घेराऊ is ambiguous.
fn check_inflected_nominal_u(word: &str, lex: &varnavinyas_kosha::Kosha) -> Option<Diagnostic> {
    if !word.contains('ऊ') {
        return None;
    }
    detachment_candidates(word, lex)
        .into_iter()
        .filter(|(_, detached)| starts_with_nominal_ending(detached))
        .find_map(|(stem, detached)| {
            let diag = check_nominal_u_stem(&stem)?;
            Some(reattach_detached_diagnostic(diag, word, &detached))
        })
}

/// An ending does not settle which word was meant: पछीको can be पछिको or
/// पक्षीको. Keep the stem's suggestion ahead of generalized whole-word rewrites,
/// which would turn पक्षिमा into पच्छिमा. The correction table still wins.
fn check_inflected_competing_spelling(
    word: &str,
    lex: &varnavinyas_kosha::Kosha,
) -> Option<Diagnostic> {
    if lex.contains(word) || !word.contains(['श', 'ष', 'छ']) {
        return None;
    }
    let mut diag = detachment_candidates(word, lex)
        .into_iter()
        .find_map(|(stem, detached)| {
            // Heuristic evidence marks the competing-spelling rule as the winner.
            let diag = check_word_rules(&stem)
                .filter(|diag| diag.evidence == DiagnosticEvidence::Heuristic)?;
            Some(reattach_detached_diagnostic(diag, word, &detached))
        })?;

    let Some(whole) = check_word_rules(word) else {
        return Some(diag);
    };
    let is_consonant_rewrite = matches!(
        whole.category,
        DiagnosticCategory::ShaShaS | DiagnosticCategory::KshaChhya
    );
    if whole.evidence == DiagnosticEvidence::Exact
        || (!is_consonant_rewrite && lex.lookup(&whole.correction).is_some())
    {
        return None;
    }
    // शनकी may still be सनकी, so keep the whole-word reading as an alternate.
    if is_consonant_rewrite
        && diag.correction != whole.correction
        && !diag
            .alternate_reasons
            .iter()
            .any(|reason| reason.correction.as_ref() == Some(&whole.correction))
    {
        diag.alternate_reasons.push(
            DiagnosticReason::new(whole.rule, whole.explanation).with_correction(whole.correction),
        );
    }
    Some(diag)
}

fn exact_sorted_analyses(word: &str) -> Vec<AffixAnalysis> {
    let mut analyses: Vec<AffixAnalysis> = analyze_affixes(word)
        .into_iter()
        .filter(|a| !a.suffixes.is_empty() && a.exact_suffix_concat)
        .collect();
    analyses.sort_by(|a, b| {
        b.stem
            .len()
            .cmp(&a.stem.len())
            .then_with(|| b.stem_support.cmp(&a.stem_support))
            .then_with(|| b.score.cmp(&a.score))
    });
    analyses
}

fn is_headword_compound_covering_suffix(
    word: &str,
    detached: &str,
    lex: &varnavinyas_kosha::Kosha,
) -> bool {
    let max_split = word.len().saturating_sub(detached.len());
    for (idx, _) in word.char_indices().skip(1) {
        if idx >= max_split {
            break;
        }
        let left = &word[..idx];
        let right = &word[idx..];
        if left.chars().count() < 2 || left.ends_with('्') {
            continue;
        }
        if lex
            .lookup(left)
            .is_some_and(|entry| !entry.pos.starts_with("उपसर्ग"))
            && lex.lookup(right).is_some()
        {
            return true;
        }
    }
    false
}

fn resolve_inflected_word(word: &str, lex: &varnavinyas_kosha::Kosha) -> InflectedResolution {
    let mut saw_attested_stem = false;
    let mut clean_inflection: Option<(usize, usize)> = None;
    for analysis in exact_sorted_analyses(word) {
        if varnavinyas_akshar::split_aksharas(&analysis.stem).len() < 2 {
            continue;
        }
        let Some(detached) = word.strip_prefix(&analysis.stem) else {
            continue;
        };
        if detached.is_empty()
            || should_prefer_whole_word_over_short_nipat_split(&analysis.stem, detached, lex)
        {
            continue;
        }
        let is_headword = analysis.stem_support == StemSupport::Headword;
        let is_attested = analysis.stem_support.is_attested();
        let is_progressive = analysis.stem_support == StemSupport::ProgressiveVerb;
        if !is_attested
            && !is_progressive
            && (saw_attested_stem || is_headword_compound_covering_suffix(word, detached, lex))
        {
            continue;
        }
        if is_attested || is_progressive {
            saw_attested_stem = true;
        }
        if let Some(diag) = check_word_rules(&analysis.stem) {
            if !matches!(diag.kind, DiagnosticKind::Ambiguous)
                && diag.category != DiagnosticCategory::Halanta
                && (is_attested || lex.is_correction_target(&diag.correction))
            {
                let candidate = format!("{}{}", diag.correction, detached);
                let candidate_supported =
                    (is_headword && !lex.contains(word) && is_inflectional_suffix_stack(&analysis))
                        || if is_attested
                            || matches!(
                                diag.category,
                                DiagnosticCategory::Chandrabindu | DiagnosticCategory::ShuddhaTable
                            )
                        {
                            lex.contains(&candidate)
                                || lex.lookup(&candidate).is_some()
                                || has_supported_analysis(&candidate)
                        } else {
                            lex.contains(&candidate) || lex.lookup(&candidate).is_some()
                        };
                if candidate_supported {
                    return InflectedResolution::Diagnostic(reattach_detached_diagnostic(
                        diag, word, detached,
                    ));
                }
            }
            // A stem that triggered a rule diagnostic is not a clean stem:
            // never treat a rejected correction as a clean headword inflection.
            if is_headword {
                break;
            }
            continue;
        }
        let has_nonstandard_suffix = analysis.suffix_segments.iter().any(|seg| seg.text == "हरु");
        if !has_nonstandard_suffix
            && (is_attested || is_progressive)
            && (is_inflectional_suffix_stack(&analysis) || !lex.contains(word))
            && clean_inflection.is_none()
        {
            clean_inflection = Some((analysis.stem.len(), analysis.suffix_segments.len()));
        }
        if is_headword && !has_nonstandard_suffix {
            break;
        }
    }

    if let Some((clean_stem_len, suffix_count)) = clean_inflection {
        if suffix_count >= 2 {
            for (stem, detached) in detachment_candidates(word, lex) {
                if stem.len() <= clean_stem_len
                    || should_prefer_whole_word_over_short_nipat_split(&stem, &detached, lex)
                {
                    continue;
                }
                let Some(diag) = check_word_rules(&stem) else {
                    continue;
                };
                if matches!(diag.kind, DiagnosticKind::Ambiguous)
                    || diag.category == DiagnosticCategory::Halanta
                {
                    continue;
                }
                let candidate = format!("{}{}", diag.correction, detached);
                if lex.contains(&candidate)
                    || lex.lookup(&candidate).is_some()
                    || has_supported_analysis(&candidate)
                {
                    return InflectedResolution::Diagnostic(reattach_detached_diagnostic(
                        diag, word, &detached,
                    ));
                }
            }
        }
        return InflectedResolution::CleanHeadwordInflection;
    }

    InflectedResolution::NoMatch
}

fn reattach_detached_diagnostic(mut diag: Diagnostic, word: &str, detached: &str) -> Diagnostic {
    diag.span = (0, word.len());
    diag.incorrect = word.to_string();
    diag.correction.push_str(detached);
    // Alternates replace the same token, so they need the ending too.
    for reason in &mut diag.alternate_reasons {
        if let Some(correction) = &mut reason.correction {
            correction.push_str(detached);
        }
    }
    diag
}

fn apply_orthography_mode(mut diag: Diagnostic, mode: OrthographyMode) -> Diagnostic {
    if mode != OrthographyMode::CommonEditorial {
        return diag;
    }
    if let Some(variant) = ACCEPTED_ORTHOGRAPHIC_VARIANTS.iter().find(|variant| {
        diag.incorrect == variant.common
            && diag.correction == variant.strict
            && diag.category == variant.category
    }) {
        debug_assert!(!variant.source_note.is_empty());
        diag.kind = DiagnosticKind::Variant;
        diag.confidence = diag.confidence.min(0.72);
        diag.explanation = format!("{}। {}", variant.reason, diag.explanation);
    }
    diag
}

fn is_bracketed_abbreviation_token(text: &str, token: &AnalyzedToken) -> bool {
    if !text[token.end..].starts_with('.') {
        return false;
    }
    if varnavinyas_akshar::split_aksharas(token.source_text(text)).len() > 2 {
        return false;
    }

    let mut open_bracket = None;
    for ch in text[..token.start].chars().rev() {
        match ch {
            '\n' | ']' | ')' => break,
            '[' | '(' => {
                open_bracket = Some(ch);
                break;
            }
            _ => {}
        }
    }
    let expected_close = match open_bracket {
        Some('[') => ']',
        Some('(') => ')',
        _ => return false,
    };

    for ch in text[token.end + 1..].chars() {
        if ch == '\n' {
            return false;
        }
        if ch == expected_close {
            return true;
        }
    }
    false
}

/// Check full text with runtime options.
pub fn check_text_with_options(text: &str, options: CheckOptions) -> Vec<Diagnostic> {
    let mut collector = PassCollector::new();
    let mut blocked_spans: HashSet<(usize, usize)> = HashSet::new();

    // Word-level checks (suffix-aware: checks stem, spans full token)
    let tokens = tokenize_analyzed(text);
    let abbreviations = varnavinyas_lekhya::dotted_abbreviation_spans(text);
    for &(start, end) in &abbreviations {
        let abbr = &text[start..end];
        if let Some(canonical) = varnavinyas_prakriya::normalize_dotted_abbreviation(abbr) {
            let diag = Diagnostic {
                evidence: DiagnosticEvidence::Exact,
                span: (start, end),
                incorrect: abbr.to_string(),
                correction: canonical.to_string(),
                rule: Rule::VarnaVinyasNiyam(varnavinyas_prakriya::PS_ABBREVIATION_RULE_CODE),
                explanation: varnavinyas_prakriya::PS_ABBREVIATION_DOTTED_EXPLANATION.to_string(),
                category: DiagnosticCategory::HrasvaDirgha,
                kind: DiagnosticKind::Error,
                confidence: 1.0,
                alternate_reasons: Vec::new(),
            };
            blocked_spans.insert(diag.span);
            collector.push(DiagnosticPass::Word, diag);
        }
    }
    for token in &tokens {
        if abbreviations
            .iter()
            .any(|&(start, end)| start <= token.start && token.end <= end)
            || is_bracketed_abbreviation_token(text, token)
        {
            continue;
        }
        // Match the public word-checking order: whole-word rules first, then
        // supported suffix detachment. A guessed suffix stack must not hide
        // an existing correction such as मीलेको -> मिलेको.
        if let Some((mut diag, pass)) = check_word_tagged(token.source_text(text), options) {
            diag.span = (token.start, token.end);

            if !matches!(diag.kind, DiagnosticKind::Ambiguous) {
                blocked_spans.insert(diag.span);
            }
            collector.push(pass, diag);
        }
    }

    collector.run_pass(DiagnosticPass::Tiryak, |diagnostics| {
        add_tiryak_diagnostics(text, &tokens, &mut blocked_spans, diagnostics);
    });
    collector.run_pass(DiagnosticPass::Padayog, |diagnostics| {
        add_padayog_padabiyog_diagnostics(text, &tokens, &mut blocked_spans, diagnostics);
        add_generalized_padayog_padabiyog_diagnostics(
            text,
            &tokens,
            &mut blocked_spans,
            diagnostics,
        );
    });
    collector.resolve_overlaps();
    resolve_competing_readings(text, &tokens, &mut blocked_spans, &mut collector);
    collector.run_pass(DiagnosticPass::Context, |diagnostics| {
        add_context_diagnostics(text, &tokens, &mut blocked_spans, diagnostics);
    });

    if options.grammar {
        collector.run_pass(DiagnosticPass::Style, |diagnostics| {
            add_style_variant_diagnostics(text, &tokens, &mut blocked_spans, diagnostics);
            add_halanta_joiner_suggestions(text, &tokens, diagnostics);
        });
    }

    #[cfg(feature = "grammar-pass")]
    if options.grammar {
        let mut grammar_diagnostics = Vec::new();
        add_grammar_diagnostics(&tokens, &blocked_spans, &mut grammar_diagnostics);
        collector.extend_pass(DiagnosticPass::Grammar, grammar_diagnostics);
    }

    // Punctuation checks
    let punctuation_kind = match options.punctuation_mode {
        PunctuationMode::Strict => DiagnosticKind::Error,
        PunctuationMode::NormalizedEditorial => DiagnosticKind::Variant,
    };
    let punctuation_confidence = match options.punctuation_mode {
        PunctuationMode::Strict => 1.0,
        PunctuationMode::NormalizedEditorial => 0.72,
    };

    collector.extend_pass(
        DiagnosticPass::Punctuation,
        punctuation_diagnostics(text, punctuation_kind, punctuation_confidence),
    );
    collector.resolve_overlaps();

    let mut diagnostics = collector.into_diagnostics();

    if !options.include_noop_heuristics {
        diagnostics.retain(|d| !is_noop_heuristic_diagnostic(d));
    }

    diagnostics.sort_by_key(|d| d.span.0);
    diagnostics
}

fn is_noop_heuristic_diagnostic(d: &Diagnostic) -> bool {
    if d.incorrect != d.correction {
        return false;
    }
    if !matches!(d.kind, DiagnosticKind::Variant | DiagnosticKind::Ambiguous) {
        return false;
    }
    matches!(d.rule, Rule::Vyakaran(_))
}

/// Check a full text and return all diagnostics.
///
/// Pipeline:
/// 1. Tokenize into Devanagari word tokens
/// 2. For each token: derive (rules) → kosha (lexicon validation)
/// 3. Run lekhya punctuation checks
/// 4. Return all diagnostics sorted by span
pub fn check_text(text: &str) -> Vec<Diagnostic> {
    check_text_with_options(text, CheckOptions::default())
}

#[cfg(feature = "grammar-pass")]
#[cfg(test)]
mod noop_heuristic_tests {
    use super::*;
    use crate::DiagnosticCategory;

    #[test]
    fn filters_noop_grammar_variant() {
        let d = Diagnostic {
            evidence: crate::DiagnosticEvidence::Generalized,
            span: (0, 6),
            incorrect: "सुनारलाई".to_string(),
            correction: "सुनारलाई".to_string(),
            rule: Rule::Vyakaran("morph-ambiguity"),
            explanation: "x".to_string(),
            category: DiagnosticCategory::ShuddhaTable,
            kind: DiagnosticKind::Variant,
            confidence: 0.55,
            alternate_reasons: Vec::new(),
        };
        assert!(is_noop_heuristic_diagnostic(&d));
    }

    #[test]
    fn keeps_non_noop_diagnostic() {
        let d = Diagnostic {
            evidence: crate::DiagnosticEvidence::Generalized,
            span: (0, 3),
            incorrect: "हरु".to_string(),
            correction: "हरू".to_string(),
            rule: Rule::VarnaVinyasNiyam("3(ई)"),
            explanation: "x".to_string(),
            category: DiagnosticCategory::HrasvaDirgha,
            kind: DiagnosticKind::Error,
            confidence: 1.0,
            alternate_reasons: Vec::new(),
        };
        assert!(!is_noop_heuristic_diagnostic(&d));
    }
}
