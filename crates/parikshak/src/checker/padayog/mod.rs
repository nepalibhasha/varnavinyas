mod helpers;
mod joins;
mod personal_names;
mod saishanik;
mod splits;

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use varnavinyas_prakriya::{DiagnosticKind, Rule};

use crate::diagnostic::{Diagnostic, DiagnosticCategory};
use crate::tokenizer::AnalyzedToken;

use super::arbitration::overlaps_existing_span;
use super::common::is_word_boundary;
use super::padayog_rules::PADAYOG_PADABIYOG_RULES;

use joins::{
    add_generalized_padayog_subrule_2_pratyaya_join,
    add_generalized_padayog_subrule_3_vibhakti_join,
    add_generalized_padayog_subrule_4_namayogi_join,
    add_generalized_padayog_subrule_9_samyogak_join, add_generalized_padayog_subrule_11_sarah_join,
};
use saishanik::{
    add_generalized_saishanik_bound_element_join, add_generalized_saishanik_comparison_split,
    add_generalized_saishanik_ekarthi_join, add_generalized_saishanik_gari_split,
    add_generalized_saishanik_institutional_split, add_generalized_saishanik_jana_split,
    add_generalized_saishanik_middle_name_join, add_generalized_saishanik_multiword_samasa_split,
    add_generalized_saishanik_namik_kriya_split, add_generalized_saishanik_swarup_join,
    add_generalized_saishanik_title_name_split,
};
use splits::{
    add_generalized_padabiyog_subrule_2_vibhakti_pachhi_namayogi_split,
    add_generalized_padabiyog_subrule_3_lagi_nimti_split,
    add_generalized_padabiyog_subrule_4_nipat_split,
    add_generalized_padabiyog_subrule_6_aspect_split,
    add_generalized_padabiyog_subrule_7_ne_cha_split,
    add_generalized_padabiyog_subrule_9_nu_n_pachhi_kriya_split,
    add_generalized_padabiyog_subrule_10_sarthak_dwitva_split,
};

struct RewriteIndex {
    single: HashMap<&'static str, (usize, usize)>,
    pair: HashMap<(&'static str, &'static str), (usize, usize)>,
}

static REWRITE_INDEX: LazyLock<RewriteIndex> = LazyLock::new(|| {
    let mut single = HashMap::new();
    let mut pair = HashMap::new();
    for (rule_idx, rule) in PADAYOG_PADABIYOG_RULES.iter().enumerate() {
        for (rw_idx, rw) in rule.rewrites.iter().enumerate() {
            if let Some((left, right)) = rw.incorrect.split_once(' ') {
                debug_assert!(!right.contains(' '));
                let prev = pair.insert((left, right), (rule_idx, rw_idx));
                debug_assert!(prev.is_none());
            } else {
                let prev = single.insert(rw.incorrect, (rule_idx, rw_idx));
                debug_assert!(prev.is_none());
            }
        }
    }
    RewriteIndex { single, pair }
});

pub(crate) fn add_padayog_padabiyog_diagnostics(
    text: &str,
    tokens: &[AnalyzedToken],
    blocked_spans: &mut HashSet<(usize, usize)>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if tokens.is_empty() {
        return;
    }
    let index = &*REWRITE_INDEX;
    let mut hits: Vec<(usize, usize, usize, usize)> = Vec::new();

    for token in tokens {
        let word = token.source_text(text);
        if let Some(&(rule_idx, rw_idx)) = index.single.get(word) {
            hits.push((rule_idx, rw_idx, token.start, token.end));
        }
    }
    for pair in tokens.windows(2) {
        if &text[pair[0].end..pair[1].start] == " " {
            let left = pair[0].source_text(text);
            let right = pair[1].source_text(text);
            if let Some(&(rule_idx, rw_idx)) = index.pair.get(&(left, right)) {
                hits.push((rule_idx, rw_idx, pair[0].start, pair[1].end));
            }
        }
    }
    if hits.len() > 1 {
        hits.sort_unstable();
    }

    for (rule_idx, rw_idx, start, end) in hits {
        let rule = &PADAYOG_PADABIYOG_RULES[rule_idx];
        let rw = &rule.rewrites[rw_idx];
        let span = (start, end);

        if blocked_spans.contains(&span) || overlaps_existing_span(diagnostics, span) {
            continue;
        }
        if !is_word_boundary(text, start, end) {
            continue;
        }

        diagnostics.push(Diagnostic {
            evidence: crate::DiagnosticEvidence::Exact,
            span,
            incorrect: rw.incorrect.to_string(),
            correction: rw.correct.to_string(),
            rule: Rule::VarnaVinyasNiyam("3(घ)"),
            explanation: format!(
                "पदयोग/पदवियोग [{} | {}]: {}",
                rule.code, rule.label, rw.explanation
            ),
            category: DiagnosticCategory::ShuddhaTable,
            kind: DiagnosticKind::Error,
            confidence: 0.95,
            alternate_reasons: Vec::new(),
        });
        blocked_spans.insert(span);
    }
}

pub(crate) fn add_generalized_padayog_padabiyog_diagnostics(
    text: &str,
    tokens: &[AnalyzedToken],
    blocked_spans: &mut HashSet<(usize, usize)>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    // TODO(3(घ)-पदयोग-१): generalized upasarga joining needs morphology-aware validation.
    add_generalized_padayog_subrule_2_pratyaya_join(text, tokens, blocked_spans, diagnostics);
    add_generalized_padayog_subrule_3_vibhakti_join(text, tokens, blocked_spans, diagnostics);
    add_generalized_padayog_subrule_4_namayogi_join(text, tokens, blocked_spans, diagnostics);
    // TODO(3(घ)-पदयोग-५): generalized samasta joining needs compound-aware ranking.
    // TODO(3(घ)-पदयोग-६): generalized nirarthak dvitva joining needs reduplication-aware guards.
    // TODO(3(घ)-पदयोग-७): generalized akaran-'न' joining needs stronger sentence context.
    // TODO(3(घ)-पदयोग-८): generalized milit kriyapad joining needs a dedicated verb-complex analyzer.
    add_generalized_padayog_subrule_9_samyogak_join(text, tokens, blocked_spans, diagnostics);
    // TODO(3(घ)-पदयोग-१०): generalized ota/varga/sambandhi joining needs curated semantic inventories.
    add_generalized_padayog_subrule_11_sarah_join(text, tokens, blocked_spans, diagnostics);

    // TODO(3(घ)-पदवियोग-१): broad baseline principle; not a standalone rewrite rule.
    add_generalized_padabiyog_subrule_2_vibhakti_pachhi_namayogi_split(
        text,
        tokens,
        blocked_spans,
        diagnostics,
    );
    add_generalized_padabiyog_subrule_3_lagi_nimti_split(text, tokens, blocked_spans, diagnostics);
    add_generalized_padabiyog_subrule_4_nipat_split(text, tokens, blocked_spans, diagnostics);
    // TODO(3(घ)-पदवियोग-५): generalized 'न' conjunction splitting needs sentence-level coordination cues.
    add_generalized_padabiyog_subrule_6_aspect_split(text, tokens, blocked_spans, diagnostics);
    add_generalized_padabiyog_subrule_7_ne_cha_split(text, tokens, blocked_spans, diagnostics);
    // TODO(3(घ)-पदवियोग-८): generalized split with intervening nipat needs multi-token verb analysis.
    add_generalized_padabiyog_subrule_9_nu_n_pachhi_kriya_split(
        text,
        tokens,
        blocked_spans,
        diagnostics,
    );
    add_generalized_padabiyog_subrule_10_sarthak_dwitva_split(
        text,
        tokens,
        blocked_spans,
        diagnostics,
    );
    // TODO(3(घ)-पदवियोग-११): generalized classifier splitting needs a curated classifier inventory.
    // TODO(3(घ)-पदवियोग-१२): generalized title-name splitting needs named-entity inventories.
    // TODO(3(घ)-पदवियोग-१३): generalized adjective-noun splitting needs stronger syntax than spacing heuristics.
    add_generalized_saishanik_comparison_split(text, tokens, blocked_spans, diagnostics);
    add_generalized_saishanik_swarup_join(text, tokens, blocked_spans, diagnostics);
    add_generalized_saishanik_middle_name_join(text, tokens, blocked_spans, diagnostics);
    add_generalized_saishanik_ekarthi_join(text, tokens, blocked_spans, diagnostics);
    add_generalized_saishanik_bound_element_join(text, tokens, blocked_spans, diagnostics);
    add_generalized_saishanik_namik_kriya_split(text, tokens, blocked_spans, diagnostics);
    add_generalized_saishanik_gari_split(text, tokens, blocked_spans, diagnostics);
    add_generalized_saishanik_jana_split(text, tokens, blocked_spans, diagnostics);
    add_generalized_saishanik_multiword_samasa_split(text, tokens, blocked_spans, diagnostics);
    add_generalized_saishanik_institutional_split(text, tokens, blocked_spans, diagnostics);
    add_generalized_saishanik_title_name_split(text, tokens, blocked_spans, diagnostics);
}
