use varnavinyas_prakriya::DiagnosticKind;

use crate::diagnostic::{Diagnostic, DiagnosticReason};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum DiagnosticPass {
    Word,
    Tiryak,
    Padayog,
    Context,
    Style,
    #[cfg_attr(not(feature = "grammar-pass"), allow(dead_code))]
    Grammar,
    Punctuation,
}

impl DiagnosticPass {
    fn rank(self) -> u8 {
        match self {
            Self::Word => 6,
            Self::Tiryak => 5,
            Self::Padayog => 4,
            Self::Context => 3,
            Self::Style => 2,
            Self::Grammar => 1,
            Self::Punctuation => 0,
        }
    }
}

/// Collects text-pipeline diagnostics alongside their producing pass so overlap
/// arbitration uses explicit pass identity rather than parsing rule strings.
pub(super) struct PassCollector {
    diagnostics: Vec<Diagnostic>,
    passes: Vec<DiagnosticPass>,
}

impl PassCollector {
    pub(super) fn new() -> Self {
        Self {
            diagnostics: Vec::new(),
            passes: Vec::new(),
        }
    }

    pub(super) fn push(&mut self, pass: DiagnosticPass, diagnostic: Diagnostic) {
        self.diagnostics.push(diagnostic);
        self.passes.push(pass);
    }

    pub(super) fn extend_pass(
        &mut self,
        pass: DiagnosticPass,
        iter: impl IntoIterator<Item = Diagnostic>,
    ) {
        for diagnostic in iter {
            self.push(pass, diagnostic);
        }
    }

    pub(super) fn run_pass(&mut self, pass: DiagnosticPass, f: impl FnOnce(&mut Vec<Diagnostic>)) {
        #[cfg(debug_assertions)]
        let before = self.diagnostics.len();
        #[cfg(debug_assertions)]
        let prefix_snapshot: Vec<_> = self
            .diagnostics
            .iter()
            .map(|d| (d.span, d.incorrect.clone(), d.correction.clone(), d.kind))
            .collect();
        f(&mut self.diagnostics);
        #[cfg(debug_assertions)]
        assert!(
            self.diagnostics.len() >= before
                && self.diagnostics[..before].iter().enumerate().all(|(i, d)| {
                    (d.span, d.incorrect.as_str(), d.correction.as_str(), d.kind)
                        == (
                            prefix_snapshot[i].0,
                            prefix_snapshot[i].1.as_str(),
                            prefix_snapshot[i].2.as_str(),
                            prefix_snapshot[i].3,
                        )
                }),
            "checker passes must be append-only so PassCollector pass tags stay aligned"
        );
        self.passes.resize(self.diagnostics.len(), pass);
    }

    pub(super) fn resolve_overlaps(&mut self) {
        resolve_tagged_overlaps(&mut self.diagnostics, &mut self.passes);
    }

    pub(super) fn into_diagnostics(self) -> Vec<Diagnostic> {
        self.diagnostics
    }
}

use crate::DiagnosticEvidence as Specificity;

#[derive(Debug, Clone, Copy)]
struct Candidate<'a> {
    diagnostic: &'a Diagnostic,
    pass: DiagnosticPass,
    specificity: Specificity,
}

impl<'a> Candidate<'a> {
    fn new(diagnostic: &'a Diagnostic, pass: DiagnosticPass) -> Self {
        Self {
            diagnostic,
            pass,
            specificity: diagnostic.evidence,
        }
    }

    fn is_padayog(self) -> bool {
        self.pass == DiagnosticPass::Padayog
    }

    fn is_punctuation(self) -> bool {
        self.pass == DiagnosticPass::Punctuation
    }

    fn precedence_tuple(self) -> (u8, u8, u8, u16) {
        (
            kind_rank(self.diagnostic.kind),
            self.specificity.rank(),
            self.pass.rank(),
            confidence_rank(self.diagnostic.confidence),
        )
    }
}

fn resolve_tagged_overlaps(diagnostics: &mut Vec<Diagnostic>, passes: &mut Vec<DiagnosticPass>) {
    debug_assert_eq!(diagnostics.len(), passes.len());
    resolve_span_overlaps(diagnostics, passes);
    merge_same_replacement_diagnostics(diagnostics, passes);
}

fn resolve_span_overlaps(diagnostics: &mut Vec<Diagnostic>, passes: &mut Vec<DiagnosticPass>) {
    if diagnostics.len() <= 1 {
        return;
    }
    let mut remove = vec![false; diagnostics.len()];

    if diagnostics.len() <= 16 {
        for i in 0..diagnostics.len() {
            if remove[i] {
                continue;
            }
            for j in (i + 1)..diagnostics.len() {
                if remove[j] {
                    continue;
                }

                let left = Candidate::new(&diagnostics[i], passes[i]);
                let right = Candidate::new(&diagnostics[j], passes[j]);
                let Some(winner) = overlap_winner(left, right) else {
                    continue;
                };

                if winner == 0 {
                    remove[j] = true;
                } else {
                    remove[i] = true;
                    break;
                }
            }
        }
    } else {
        let mut order: Vec<usize> = (0..diagnostics.len()).collect();
        order.sort_by_key(|&idx| diagnostics[idx].span.0);
        for a_pos in 0..order.len() {
            let i = order[a_pos];
            if remove[i] {
                continue;
            }
            let end_i = diagnostics[i].span.1;
            for &j in &order[(a_pos + 1)..] {
                if diagnostics[j].span.0 >= end_i {
                    break;
                }
                if remove[j] {
                    continue;
                }

                let left = Candidate::new(&diagnostics[i], passes[i]);
                let right = Candidate::new(&diagnostics[j], passes[j]);
                let Some(winner) = overlap_winner(left, right) else {
                    continue;
                };

                if winner == 0 {
                    remove[j] = true;
                } else {
                    remove[i] = true;
                    break;
                }
            }
        }
    }

    retain_by_remove_mask(diagnostics, &remove);
    retain_by_remove_mask(passes, &remove);
}

fn retain_by_remove_mask<T>(items: &mut Vec<T>, remove: &[bool]) {
    let mut idx = 0;
    items.retain(|_| {
        let keep = !remove[idx];
        idx += 1;
        keep
    });
}

fn overlap_winner(left: Candidate<'_>, right: Candidate<'_>) -> Option<usize> {
    // Rule 4: punctuation is independent unless it overlaps a non-punctuation
    // diagnostic; in an overlap, non-punctuation wins.
    if left.is_punctuation() != right.is_punctuation() {
        if spans_overlap(left.diagnostic.span, right.diagnostic.span) {
            return Some(if left.is_punctuation() { 1 } else { 0 });
        }
        return None;
    }

    if !(left.is_padayog() || right.is_padayog()) {
        return None;
    }

    if left.diagnostic.span == right.diagnostic.span {
        return higher_precedence_index(left, right);
    }

    if left.is_padayog() && contains_span(left.diagnostic.span, right.diagnostic.span) {
        if padayog_replacement_subsumes_nested(left, right) {
            return Some(0);
        }
        return higher_precedence_index(left, right);
    }
    if right.is_padayog() && contains_span(right.diagnostic.span, left.diagnostic.span) {
        if padayog_replacement_subsumes_nested(right, left) {
            return Some(1);
        }
        return higher_precedence_index(left, right);
    }

    None
}

fn spans_overlap(a: (usize, usize), b: (usize, usize)) -> bool {
    a.0 < b.1 && b.0 < a.1
}

fn higher_precedence_index(left: Candidate<'_>, right: Candidate<'_>) -> Option<usize> {
    match left.precedence_tuple().cmp(&right.precedence_tuple()) {
        std::cmp::Ordering::Greater => Some(0),
        std::cmp::Ordering::Less => Some(1),
        std::cmp::Ordering::Equal => None,
    }
}

fn padayog_replacement_subsumes_nested(padayog: Candidate<'_>, nested: Candidate<'_>) -> bool {
    if kind_rank(padayog.diagnostic.kind) <= kind_rank(DiagnosticKind::Ambiguous) {
        return false;
    }

    let Some(relative_start) = nested
        .diagnostic
        .span
        .0
        .checked_sub(padayog.diagnostic.span.0)
    else {
        return false;
    };
    let Some(relative_end) = nested
        .diagnostic
        .span
        .1
        .checked_sub(padayog.diagnostic.span.0)
    else {
        return false;
    };
    let Some(nested_source) = padayog
        .diagnostic
        .incorrect
        .get(relative_start..relative_end)
    else {
        return false;
    };
    if nested_source != nested.diagnostic.incorrect {
        return false;
    }

    // Padayog/padabiyog rewrites change spacing. Apply the nested correction at
    // its actual relative span, then compare both results without whitespace.
    // This avoids treating a matching correction on a repeated, different
    // occurrence as evidence that the nested diagnostic was incorporated.
    let mut expected = String::with_capacity(
        padayog.diagnostic.incorrect.len() - nested_source.len()
            + nested.diagnostic.correction.len(),
    );
    expected.push_str(&padayog.diagnostic.incorrect[..relative_start]);
    expected.push_str(&nested.diagnostic.correction);
    expected.push_str(&padayog.diagnostic.incorrect[relative_end..]);

    without_whitespace(&expected) == without_whitespace(&padayog.diagnostic.correction)
}

fn without_whitespace(text: &str) -> String {
    text.chars().filter(|ch| !ch.is_whitespace()).collect()
}

fn contains_span(outer: (usize, usize), inner: (usize, usize)) -> bool {
    outer != inner && outer.0 <= inner.0 && inner.1 <= outer.1
}

pub(super) fn overlaps_existing_span(
    diagnostics: &[Diagnostic],
    candidate: (usize, usize),
) -> bool {
    diagnostics
        .iter()
        .filter(|diagnostic| blocks_overlapping_candidate(diagnostic))
        .any(|diagnostic| diagnostic.span.0 < candidate.1 && candidate.0 < diagnostic.span.1)
}

fn blocks_overlapping_candidate(diagnostic: &Diagnostic) -> bool {
    kind_rank(diagnostic.kind) > kind_rank(DiagnosticKind::Ambiguous)
}

fn kind_rank(kind: DiagnosticKind) -> u8 {
    match kind {
        DiagnosticKind::Error => 3,
        DiagnosticKind::Variant => 2,
        DiagnosticKind::Ambiguous => 1,
    }
}

fn confidence_rank(confidence: f32) -> u16 {
    (confidence.clamp(0.0, 1.0) * 1000.0).round() as u16
}

fn merge_same_replacement_diagnostics(
    diagnostics: &mut Vec<Diagnostic>,
    passes: &mut Vec<DiagnosticPass>,
) {
    if diagnostics.len() <= 1 {
        return;
    }
    let mut merged: Vec<Diagnostic> = Vec::with_capacity(diagnostics.len());
    let mut merged_passes: Vec<DiagnosticPass> = Vec::with_capacity(passes.len());

    for (diagnostic, pass) in diagnostics.drain(..).zip(passes.drain(..)) {
        if let Some(idx) = merged
            .iter()
            .position(|existing| has_same_replacement(existing, &diagnostic))
        {
            merge_duplicate_into(&mut merged[idx], &mut merged_passes[idx], diagnostic, pass);
        } else {
            merged.push(diagnostic);
            merged_passes.push(pass);
        }
    }

    *diagnostics = merged;
    *passes = merged_passes;
}

fn has_same_replacement(left: &Diagnostic, right: &Diagnostic) -> bool {
    left.span == right.span && left.correction == right.correction
}

fn merge_duplicate_into(
    existing: &mut Diagnostic,
    existing_pass: &mut DiagnosticPass,
    duplicate: Diagnostic,
    duplicate_pass: DiagnosticPass,
) {
    if Candidate::new(&duplicate, duplicate_pass).precedence_tuple()
        > Candidate::new(existing, *existing_pass).precedence_tuple()
    {
        let old_primary = std::mem::replace(existing, duplicate);
        *existing_pass = duplicate_pass;
        push_primary_as_alternate(existing, &old_primary);
        for reason in old_primary.alternate_reasons {
            push_unique_reason(existing, reason);
        }
    } else {
        push_primary_as_alternate(existing, &duplicate);
        for reason in duplicate.alternate_reasons {
            push_unique_reason(existing, reason);
        }
    }
}

fn push_primary_as_alternate(diagnostic: &mut Diagnostic, alternate: &Diagnostic) {
    push_unique_reason(
        diagnostic,
        DiagnosticReason {
            rule: alternate.rule,
            explanation: alternate.explanation.clone(),
            correction: Some(alternate.correction.clone()),
            category: None,
        },
    );
}

fn push_unique_reason(diagnostic: &mut Diagnostic, reason: DiagnosticReason) {
    if reason_matches_primary(diagnostic, &reason) {
        return;
    }
    if diagnostic
        .alternate_reasons
        .iter()
        .any(|existing| same_reason(existing, &reason))
    {
        return;
    }
    diagnostic.alternate_reasons.push(reason);
}

fn reason_matches_primary(diagnostic: &Diagnostic, reason: &DiagnosticReason) -> bool {
    diagnostic.rule == reason.rule
        && diagnostic.explanation == reason.explanation
        && reason.correction.as_deref() == Some(diagnostic.correction.as_str())
}

fn same_reason(left: &DiagnosticReason, right: &DiagnosticReason) -> bool {
    left.rule == right.rule
        && left.explanation == right.explanation
        && left.correction == right.correction
        && left.category == right.category
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DiagnosticCategory;
    use varnavinyas_prakriya::Rule;

    fn resolve_pairs(entries: Vec<(DiagnosticPass, Diagnostic)>) -> Vec<Diagnostic> {
        let mut collector = PassCollector::new();
        for (pass, diag) in entries {
            collector.push(pass, diag);
        }
        collector.resolve_overlaps();
        collector.into_diagnostics()
    }

    fn diagnostic(
        span: (usize, usize),
        rule: Rule,
        kind: DiagnosticKind,
        incorrect: &str,
    ) -> Diagnostic {
        diagnostic_with(span, rule, kind, incorrect, "y", "x", Vec::new())
    }

    fn diagnostic_with(
        span: (usize, usize),
        rule: Rule,
        kind: DiagnosticKind,
        incorrect: &str,
        correction: &str,
        explanation: &str,
        alternate_reasons: Vec<DiagnosticReason>,
    ) -> Diagnostic {
        Diagnostic {
            evidence: crate::DiagnosticEvidence::Generalized,
            span,
            incorrect: incorrect.to_string(),
            correction: correction.to_string(),
            rule,
            explanation: explanation.to_string(),
            category: DiagnosticCategory::ShuddhaTable,
            kind,
            confidence: 1.0,
            alternate_reasons,
        }
    }

    #[test]
    fn padayog_error_suppresses_weaker_nested_variant() {
        let diagnostics = resolve_pairs(vec![
            (
                DiagnosticPass::Padayog,
                diagnostic(
                    (0, 12),
                    Rule::VarnaVinyasNiyam("3(घ)"),
                    DiagnosticKind::Error,
                    "padayog",
                ),
            ),
            (
                DiagnosticPass::Style,
                diagnostic(
                    (3, 9),
                    Rule::Vyakaran("section4-phrase-style"),
                    DiagnosticKind::Variant,
                    "nested",
                ),
            ),
        ]);

        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].incorrect, "padayog");
    }

    #[test]
    fn nested_word_error_beats_weaker_padayog_span() {
        let diagnostics = resolve_pairs(vec![
            (
                DiagnosticPass::Padayog,
                diagnostic_with(
                    (0, 12),
                    Rule::VarnaVinyasNiyam("3(घ)"),
                    DiagnosticKind::Error,
                    "padayog",
                    "padayog-correct",
                    "generalized padayog explanation",
                    Vec::new(),
                ),
            ),
            (
                DiagnosticPass::Word,
                diagnostic(
                    (3, 9),
                    Rule::ShuddhaAshuddha("Section 4"),
                    DiagnosticKind::Error,
                    "nested",
                ),
            ),
        ]);

        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].incorrect, "nested");
    }

    #[test]
    fn padayog_composite_rewrite_suppresses_nested_word_error_it_subsumes() {
        let diagnostics = resolve_pairs(vec![
            (
                DiagnosticPass::Padayog,
                diagnostic_with(
                    (0, 11),
                    Rule::VarnaVinyasNiyam("3(घ)"),
                    DiagnosticKind::Error,
                    "abc def ghi",
                    "abc dufghi",
                    "generalized padayog explanation",
                    Vec::new(),
                ),
            ),
            (
                DiagnosticPass::Word,
                diagnostic_with(
                    (4, 7),
                    Rule::ShuddhaAshuddha("Section 4"),
                    DiagnosticKind::Error,
                    "def",
                    "duf",
                    "word explanation",
                    Vec::new(),
                ),
            ),
        ]);

        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].incorrect, "abc def ghi");
    }

    #[test]
    fn padayog_does_not_subsume_a_different_repeated_occurrence() {
        let diagnostics = resolve_pairs(vec![
            (
                DiagnosticPass::Padayog,
                diagnostic_with(
                    (0, 7),
                    Rule::VarnaVinyasNiyam("3(घ)"),
                    DiagnosticKind::Error,
                    "bad bad",
                    "bad good",
                    "generalized padayog explanation",
                    Vec::new(),
                ),
            ),
            (
                DiagnosticPass::Word,
                diagnostic_with(
                    (0, 3),
                    Rule::ShuddhaAshuddha("Section 4"),
                    DiagnosticKind::Error,
                    "bad",
                    "good",
                    "word explanation",
                    Vec::new(),
                ),
            ),
        ]);

        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].incorrect, "bad");
    }

    #[test]
    fn same_span_word_error_beats_generalized_padayog_candidate() {
        let diagnostics = resolve_pairs(vec![
            (
                DiagnosticPass::Padayog,
                diagnostic(
                    (0, 6),
                    Rule::VarnaVinyasNiyam("3(घ)"),
                    DiagnosticKind::Error,
                    "padayog",
                ),
            ),
            (
                DiagnosticPass::Word,
                diagnostic(
                    (0, 6),
                    Rule::ShuddhaAshuddha("Section 4"),
                    DiagnosticKind::Error,
                    "same-span",
                ),
            ),
        ]);

        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].incorrect, "same-span");
    }

    #[test]
    fn curated_padayog_particle_split_beats_generalized_word_candidate() {
        let mut padayog = diagnostic_with(
            (0, 6),
            Rule::VarnaVinyasNiyam("3(घ)"),
            DiagnosticKind::Error,
            "padayog",
            "padayog-correct",
            "शैक्षणिक व्याकरण पदवियोग (च): शब्दाश्रित निपातहरू पदवियोग गरी लेखिन्छन् ।",
            Vec::new(),
        );
        padayog.evidence = Specificity::CuratedInventory;

        let diagnostics = resolve_pairs(vec![
            (
                DiagnosticPass::Word,
                diagnostic(
                    (20, 24),
                    Rule::ShuddhaAshuddha("Section 4"),
                    DiagnosticKind::Error,
                    "unrelated",
                ),
            ),
            (DiagnosticPass::Padayog, padayog),
            (
                DiagnosticPass::Word,
                diagnostic_with(
                    (0, 6),
                    Rule::VarnaVinyasNiyam("3(क)(अ)-5"),
                    DiagnosticKind::Error,
                    "word",
                    "word-correct",
                    "x",
                    Vec::new(),
                ),
            ),
        ]);

        assert_eq!(diagnostics.len(), 2);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.incorrect == "padayog"),
            "curated padayog candidate should survive same-span generalized word rule at a nonzero index: {diagnostics:?}"
        );
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.incorrect == "unrelated"),
            "unrelated diagnostic should survive arbitration: {diagnostics:?}"
        );
    }

    #[test]
    fn ambiguous_padayog_candidate_loses_to_same_span_error() {
        let diagnostics = resolve_pairs(vec![
            (
                DiagnosticPass::Padayog,
                diagnostic_with(
                    (0, 6),
                    Rule::VarnaVinyasNiyam("3(घ)"),
                    DiagnosticKind::Ambiguous,
                    "padayog",
                    "padayog-correct",
                    "x",
                    Vec::new(),
                ),
            ),
            (
                DiagnosticPass::Word,
                diagnostic_with(
                    (0, 6),
                    Rule::ShuddhaAshuddha("Section 4"),
                    DiagnosticKind::Error,
                    "same-span",
                    "word-correct",
                    "x",
                    Vec::new(),
                ),
            ),
        ]);

        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].incorrect, "same-span");
    }

    #[test]
    fn ambiguous_padayog_candidate_loses_to_nested_error() {
        let diagnostics = resolve_pairs(vec![
            (
                DiagnosticPass::Padayog,
                diagnostic_with(
                    (0, 12),
                    Rule::VarnaVinyasNiyam("3(घ)"),
                    DiagnosticKind::Ambiguous,
                    "padayog",
                    "padayog-correct",
                    "x",
                    Vec::new(),
                ),
            ),
            (
                DiagnosticPass::Word,
                diagnostic_with(
                    (3, 9),
                    Rule::ShuddhaAshuddha("Section 4"),
                    DiagnosticKind::Error,
                    "nested",
                    "word-correct",
                    "x",
                    Vec::new(),
                ),
            ),
        ]);

        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].incorrect, "nested");
    }

    #[test]
    fn same_span_same_correction_merges_duplicate_as_alternate_reason() {
        let diagnostics = resolve_pairs(vec![
            (
                DiagnosticPass::Word,
                diagnostic_with(
                    (0, 6),
                    Rule::ShuddhaAshuddha("Section 4"),
                    DiagnosticKind::Error,
                    "primary",
                    "correct",
                    "primary explanation",
                    Vec::new(),
                ),
            ),
            (
                DiagnosticPass::Grammar,
                diagnostic_with(
                    (0, 6),
                    Rule::Vyakaran("samasa-heuristic"),
                    DiagnosticKind::Variant,
                    "duplicate",
                    "correct",
                    "secondary explanation",
                    Vec::new(),
                ),
            ),
        ]);

        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].rule, Rule::ShuddhaAshuddha("Section 4"));
        assert_eq!(diagnostics[0].alternate_reasons.len(), 1);
        assert_eq!(
            diagnostics[0].alternate_reasons[0].rule,
            Rule::Vyakaran("samasa-heuristic")
        );
        assert_eq!(
            diagnostics[0].alternate_reasons[0].explanation,
            "secondary explanation"
        );
    }

    #[test]
    fn same_span_same_correction_prefers_higher_precedence_primary() {
        let diagnostics = resolve_pairs(vec![
            (
                DiagnosticPass::Grammar,
                Diagnostic {
                    confidence: 0.55,
                    ..diagnostic_with(
                        (0, 6),
                        Rule::Vyakaran("samasa-heuristic"),
                        DiagnosticKind::Variant,
                        "weaker",
                        "correct",
                        "weaker explanation",
                        Vec::new(),
                    )
                },
            ),
            (
                DiagnosticPass::Word,
                diagnostic_with(
                    (0, 6),
                    Rule::ShuddhaAshuddha("Section 4"),
                    DiagnosticKind::Error,
                    "stronger",
                    "correct",
                    "stronger explanation",
                    Vec::new(),
                ),
            ),
        ]);

        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].rule, Rule::ShuddhaAshuddha("Section 4"));
        assert_eq!(diagnostics[0].incorrect, "stronger");
        assert_eq!(diagnostics[0].alternate_reasons.len(), 1);
        assert_eq!(
            diagnostics[0].alternate_reasons[0].rule,
            Rule::Vyakaran("samasa-heuristic")
        );
    }

    #[test]
    fn pass_rank_follows_explicit_pipeline_order_regardless_of_rule_code() {
        let ordered = [
            DiagnosticPass::Word,
            DiagnosticPass::Tiryak,
            DiagnosticPass::Padayog,
            DiagnosticPass::Context,
            DiagnosticPass::Style,
            DiagnosticPass::Grammar,
            DiagnosticPass::Punctuation,
        ];
        for pair in ordered.windows(2) {
            assert!(pair[0].rank() > pair[1].rank(), "{pair:?}");
        }

        // Identical rule code, kind, specificity, and confidence: explicit pass breaks ties.
        let diagnostics = resolve_pairs(vec![
            (
                DiagnosticPass::Padayog,
                diagnostic_with(
                    (0, 6),
                    Rule::VarnaVinyasNiyam("custom-rule"),
                    DiagnosticKind::Error,
                    "word",
                    "padayog-form",
                    "x",
                    Vec::new(),
                ),
            ),
            (
                DiagnosticPass::Word,
                diagnostic_with(
                    (0, 6),
                    Rule::VarnaVinyasNiyam("custom-rule"),
                    DiagnosticKind::Error,
                    "word",
                    "word-form",
                    "x",
                    Vec::new(),
                ),
            ),
        ]);
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].correction, "word-form");
    }

    #[test]
    fn explanation_wording_does_not_change_the_winning_correction() {
        for explanation in [
            "शैक्षणिक व्याकरण पदवियोग (च): निपात",
            "Reworded explanation without a citation",
        ] {
            let mut word = diagnostic_with(
                (0, 6),
                Rule::VarnaVinyasNiyam("3(क)"),
                DiagnosticKind::Error,
                "word",
                "whole-word",
                "table explanation",
                Vec::new(),
            );
            word.evidence = Specificity::Exact;
            let mut split = diagnostic_with(
                (0, 6),
                Rule::VarnaVinyasNiyam("3(घ)"),
                DiagnosticKind::Error,
                "word",
                "word split",
                explanation,
                Vec::new(),
            );
            split.evidence = Specificity::CuratedInventory;
            let diagnostics = resolve_pairs(vec![
                (DiagnosticPass::Padayog, split),
                (DiagnosticPass::Word, word),
            ]);
            assert_eq!(diagnostics.len(), 1);
            assert_eq!(diagnostics[0].correction, "whole-word");
        }
    }

    #[test]
    fn correction_table_beats_particle_split_with_a_general_outward_citation() {
        let diagnostics = crate::check_text("सम्धिनि");
        assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
        assert_eq!(diagnostics[0].correction, "सम्धिनी");
        assert_eq!(diagnostics[0].evidence, Specificity::Exact);
        assert!(crate::check_text("सम्धिनी").is_empty());
    }

    #[test]
    fn live_padayog_emitters_distinguish_structural_and_inventory_evidence() {
        let diagnostics = crate::check_text("रामनै चिकित्सक हो। नेपालसरकार गलत हो।");

        let nipat = diagnostics
            .iter()
            .find(|diagnostic| diagnostic.incorrect == "रामनै")
            .expect("expected live nipat padayog diagnostic");
        assert_eq!(nipat.evidence, Specificity::Generalized);

        let institutional = diagnostics
            .iter()
            .find(|diagnostic| diagnostic.incorrect == "नेपालसरकार")
            .expect("expected live institutional padayog diagnostic");
        assert_eq!(institutional.evidence, Specificity::CuratedInventory);
    }

    #[test]
    fn non_punctuation_wins_over_overlapping_punctuation() {
        let diagnostics = resolve_pairs(vec![
            (
                DiagnosticPass::Word,
                diagnostic_with(
                    (0, 9),
                    Rule::ShuddhaAshuddha("Section 4"),
                    DiagnosticKind::Error,
                    "abc-def",
                    "abcdef",
                    "word explanation",
                    Vec::new(),
                ),
            ),
            (
                DiagnosticPass::Punctuation,
                diagnostic_with(
                    (3, 4),
                    Rule::ChihnaNiyam("Section 5"),
                    DiagnosticKind::Error,
                    "-",
                    "–",
                    "punctuation explanation",
                    Vec::new(),
                ),
            ),
        ]);

        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].rule, Rule::ShuddhaAshuddha("Section 4"));
    }

    #[test]
    fn adjacent_non_overlapping_punctuation_survives_next_to_word_diagnostic() {
        let diagnostics = resolve_pairs(vec![
            (
                DiagnosticPass::Word,
                diagnostic_with(
                    (0, 6),
                    Rule::ShuddhaAshuddha("Section 4"),
                    DiagnosticKind::Error,
                    "गल्ति",
                    "गल्ती",
                    "word explanation",
                    Vec::new(),
                ),
            ),
            (
                DiagnosticPass::Punctuation,
                diagnostic_with(
                    (6, 7),
                    Rule::ChihnaNiyam("Section 5"),
                    DiagnosticKind::Error,
                    ".",
                    "।",
                    "punctuation explanation",
                    Vec::new(),
                ),
            ),
        ]);

        assert_eq!(diagnostics.len(), 2);
        assert!(
            diagnostics
                .iter()
                .any(|d| d.rule == Rule::ChihnaNiyam("Section 5"))
        );
    }

    #[test]
    fn precedence_tuple_encodes_kind_specificity_pass_confidence() {
        let word = diagnostic(
            (0, 1),
            Rule::ShuddhaAshuddha("Section 4"),
            DiagnosticKind::Error,
            "word",
        );
        let style = Diagnostic {
            confidence: 0.72,
            ..diagnostic(
                (0, 1),
                Rule::Vyakaran("section4-phrase-style-inferred-ko-ka"),
                DiagnosticKind::Variant,
                "style",
            )
        };
        let grammar = Diagnostic {
            confidence: 0.55,
            ..diagnostic(
                (0, 1),
                Rule::Vyakaran("samasa-heuristic"),
                DiagnosticKind::Ambiguous,
                "grammar",
            )
        };

        assert!(
            Candidate::new(&word, DiagnosticPass::Word).precedence_tuple()
                > Candidate::new(&style, DiagnosticPass::Style).precedence_tuple()
        );
        assert!(
            Candidate::new(&style, DiagnosticPass::Style).precedence_tuple()
                > Candidate::new(&grammar, DiagnosticPass::Grammar).precedence_tuple()
        );
    }
}
