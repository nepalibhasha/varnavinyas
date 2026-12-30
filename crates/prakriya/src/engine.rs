use crate::correction_table;
use crate::model::prakriya::{Prakriya, RuleHit};
use crate::model::rule_spec::{DiagnosticKind, RuleCategory};
use crate::model::step::Step;
use crate::runtime;

/// Derive the correct form of a word, with step-by-step rule tracing.
///
/// This is the main entry point for the correction engine.
/// It uses a hybrid approach:
/// 1. Correction table lookup (authoritative Academy standard entries)
/// 2. Pattern-based rules as fallback (generalizable heuristics)
/// 3. If neither fires, the word is considered correct.
pub fn derive(input: &str) -> Prakriya {
    if input.is_empty() {
        return Prakriya::correct("");
    }

    if let std::borrow::Cow::Owned(lookup) = varnavinyas_akshar::orthographic_lookup_form(input) {
        let mut prakriya = derive(&lookup);
        prakriya.input = input.to_string();
        if prakriya.is_correct {
            prakriya.output = input.to_string();
        } else {
            restore_shaping_controls(&mut prakriya, input);
        }
        return prakriya;
    }

    // Fast path: correction-table hits have priority 0 and are never suppressed.
    if let Some(hit) = try_correction_table_hit(input) {
        return hit.into_prakriya();
    }

    // Scan priority-sorted pattern rules and return as soon as the winner is
    // provably settled (matches `collect_rule_hits(input).into_iter().next()`).
    let mut pending_fallback: Option<RuleHit> = None;
    let mut first_non_fallback: Option<RuleHit> = None;

    for rule in runtime::pattern_rules() {
        let Some(p) = (rule.apply)(input) else {
            continue;
        };
        let hit = RuleHit {
            spec_id: Some(rule.spec.id),
            priority: rule.spec.priority,
            category: rule.spec.category,
            kind: rule.spec.kind,
            prakriya: p.with_metadata(rule.spec.category, rule.spec.kind),
        };

        if is_broad_fallback(&hit) {
            if pending_fallback.is_none() {
                pending_fallback = Some(hit);
            }
            continue;
        }

        // A heuristic adds nothing to an error that already gives its output,
        // so it must not settle the winner or suppress that error.
        if is_heuristic(&hit)
            && pending_fallback
                .as_ref()
                .is_some_and(|error| error.prakriya.output == hit.prakriya.output)
        {
            continue;
        }

        match &pending_fallback {
            None => return hit.into_prakriya(),
            Some(fallback) => {
                let suppresses_fallback = fallback.prakriya.output == hit.prakriya.output;
                if first_non_fallback.is_none() {
                    first_non_fallback = Some(hit);
                }
                if suppresses_fallback {
                    return first_non_fallback
                        .expect("non-fallback hit just stored")
                        .into_prakriya();
                }
            }
        }
    }

    if let Some(fallback) = pending_fallback {
        return fallback.into_prakriya();
    }

    // No correction needed — word is considered correct
    Prakriya::correct(input)
}

/// Collect all applicable rule hits for a word, sorted by production priority.
///
/// This is a non-breaking companion to `derive()`: callers that need the
/// current single best correction should keep using `derive()`, while tools
/// that want to surface alternate applicable rules can use this API.
pub fn collect_rule_hits(input: &str) -> Vec<RuleHit> {
    if input.is_empty() {
        return Vec::new();
    }

    if let std::borrow::Cow::Owned(lookup) = varnavinyas_akshar::orthographic_lookup_form(input) {
        let mut hits = collect_rule_hits(&lookup);
        for hit in &mut hits {
            hit.prakriya.input = input.to_string();
            restore_shaping_controls(&mut hit.prakriya, input);
        }
        return hits;
    }

    let mut hits = Vec::new();
    if let Some(hit) = try_correction_table_hit(input) {
        hits.push(hit);
    }
    hits.extend(collect_pattern_rule_hits(input));
    hits.sort_by_key(|hit| hit.priority);
    suppress_redundant_heuristics(&mut hits);
    suppress_redundant_broad_fallbacks(&mut hits);
    hits.dedup_by(rule_hits_equivalent);
    hits
}

/// Rules ran on the lookup form; show the writer's joiners in every spelling.
fn restore_shaping_controls(prakriya: &mut Prakriya, input: &str) {
    let restore = |text: &str| varnavinyas_akshar::restore_shaping_controls(input, text);
    prakriya.output = restore(&prakriya.output);
    for step in &mut prakriya.steps {
        step.before = restore(&step.before);
        step.after = restore(&step.after);
    }
}

/// Drop a heuristic whose output an earlier `Error` already gives. `hits` must be
/// in priority order. Runs before fallback suppression, so a heuristic never
/// removes the error it repeats.
fn suppress_redundant_heuristics(hits: &mut Vec<RuleHit>) {
    let mut error_outputs: Vec<String> = Vec::new();
    hits.retain(|hit| {
        if is_heuristic(hit) {
            return !error_outputs.contains(&hit.prakriya.output);
        }
        if hit.kind == DiagnosticKind::Error {
            error_outputs.push(hit.prakriya.output.clone());
        }
        true
    });
}

fn suppress_redundant_broad_fallbacks(hits: &mut Vec<RuleHit>) {
    let preferred_outputs: Vec<String> = hits
        .iter()
        .filter(|hit| !is_broad_fallback(hit))
        .map(|hit| hit.prakriya.output.clone())
        .collect();

    hits.retain(|hit| !is_broad_fallback(hit) || !preferred_outputs.contains(&hit.prakriya.output));
}

fn is_broad_fallback(hit: &RuleHit) -> bool {
    matches!(hit.spec_id, Some("hd-tadbhav"))
}

/// Rules that rest on dictionary nearness and cite no Academy subrule.
fn is_heuristic(hit: &RuleHit) -> bool {
    matches!(hit.spec_id, Some("ortho-competing-spelling"))
}

fn rule_hits_equivalent(a: &mut RuleHit, b: &mut RuleHit) -> bool {
    a.category == b.category
        && a.kind == b.kind
        && a.prakriya.output == b.prakriya.output
        && step_signatures(&a.prakriya.steps) == step_signatures(&b.prakriya.steps)
}

fn step_signatures(steps: &[Step]) -> Vec<(crate::model::rule::Rule, &str, &str, &str)> {
    steps
        .iter()
        .map(|s| {
            (
                s.rule,
                s.description.as_str(),
                s.before.as_str(),
                s.after.as_str(),
            )
        })
        .collect()
}

/// Try all pattern-based rules in priority order.
fn collect_pattern_rule_hits(input: &str) -> Vec<RuleHit> {
    runtime::pattern_rules()
        .iter()
        .filter_map(|rule| {
            (rule.apply)(input).map(|p| RuleHit {
                spec_id: Some(rule.spec.id),
                priority: rule.spec.priority,
                category: rule.spec.category,
                kind: rule.spec.kind,
                prakriya: p.with_metadata(rule.spec.category, rule.spec.kind),
            })
        })
        .collect()
}

/// Try the static correction table.
fn try_correction_table_hit(input: &str) -> Option<RuleHit> {
    let entry = correction_table::lookup(input)?;

    // Handle multi-answer entries (e.g., "धीरता/धैर्य")
    // Return the first alternative
    let output = entry.correct.split('/').next().unwrap_or(entry.correct);

    Some(RuleHit {
        spec_id: None,
        priority: 0,
        category: RuleCategory::ShuddhaTable,
        kind: DiagnosticKind::Error,
        prakriya: Prakriya::corrected(
            input,
            output,
            vec![Step::new(entry.rule, entry.description, input, output)],
        )
        .with_metadata(RuleCategory::ShuddhaTable, DiagnosticKind::Error),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::rule::Rule;

    /// Exercises the production `try_pattern_rules` path: structural rules (priority 100)
    /// must beat orthographic rules (priority 300+) for an input both would match.
    /// "श्रृङ्गार" triggers struct-shri (100). If priority ordering broke, a later
    /// rule could intercept it instead.
    #[test]
    fn production_priority_structural_beats_orthographic() {
        // श्रृङ्गार matches struct-shri (priority 100).
        // Verify the production path returns the structural correction.
        let p = collect_pattern_rule_hits("श्रृङ्गार")
            .into_iter()
            .next()
            .expect("should fire a pattern rule")
            .into_prakriya();
        assert_eq!(p.output, "शृङ्गार");
        // The first step should cite ShuddhaAshuddha (structural rule), not VarnaVinyasNiyam.
        assert!(
            matches!(p.steps[0].rule, Rule::ShuddhaAshuddha(_)),
            "Expected structural rule citation, got {:?}",
            p.steps[0].rule,
        );
    }

    #[test]
    fn collect_rule_hits_keeps_derive_winner_stable() {
        let hits = collect_rule_hits("बिद्वान");
        assert!(
            !hits.is_empty(),
            "Expected at least one hit for बिद्वान, got: {hits:?}"
        );
        assert_eq!(
            derive("बिद्वान").output,
            hits[0].prakriya.output,
            "derive() should still pick the top-priority hit"
        );
        assert_eq!(
            hits[0].prakriya.output, "विद्वान्",
            "Authoritative correction-table winner should remain stable"
        );
    }

    #[test]
    fn collect_rule_hits_deduplicates_equivalent_hits() {
        let hits = collect_rule_hits("नेपालि");
        assert_eq!(
            hits.len(),
            1,
            "Equivalent duplicate hits should be collapsed for नेपालि, got: {hits:?}"
        );
        assert_eq!(hits[0].prakriya.output, "नेपाली");
    }

    #[test]
    fn collect_rule_hits_prefers_specific_rules_over_hd_tadbhav_fallback() {
        let cases = [
            ("सूमार्ग", "3(क)(अ)-1"),
            ("अभीमान", "3(क)(आ)-1"),
            ("ऊन्नाइस", "3(क)(अ)-7"),
            ("कीसान", "3(क)(अ)-3"),
        ];

        for (input, expected_rule) in cases {
            let hits = collect_rule_hits(input);
            assert_eq!(
                hits.len(),
                1,
                "Specific numbered rule should suppress generic hd-tadbhav alternate for {input}: {hits:?}"
            );
            assert_eq!(
                hits[0].prakriya.steps[0].rule,
                Rule::VarnaVinyasNiyam(expected_rule)
            );
        }
    }

    #[test]
    fn correction_table_suppresses_same_output_hd_tadbhav_fallback() {
        let hits = collect_rule_hits("तिथीमीति");
        assert_eq!(
            hits.len(),
            1,
            "Authoritative correction-table hit should suppress the generic hd-tadbhav fallback: {hits:?}"
        );
        assert_eq!(hits[0].spec_id, None);
        assert_eq!(hits[0].prakriya.output, "तिथिमिति");
        assert_eq!(derive("तिथीमीति").output, "तिथिमिति");
    }

    #[test]
    fn collect_rule_hits_prefers_specific_final_dirgha_rules_over_kosha_fallback() {
        let hits = collect_rule_hits("भाउजु");
        assert_eq!(
            hits.len(),
            1,
            "Specific final-dirgha rule should suppress kosha-backed generic alternate: {hits:?}"
        );
        assert_eq!(hits[0].prakriya.output, "भाउजू");
        assert_eq!(
            hits[0].prakriya.steps[0].rule,
            Rule::VarnaVinyasNiyam("3(क)(ऊ)-3")
        );
    }

    #[test]
    #[ignore = "audit report comparing Section 3 correction-table holdouts against pattern rules"]
    fn audit_section3_correction_table_pattern_parity() {
        let mut exact_parity = Vec::new();
        let mut different_output = Vec::new();
        let mut no_pattern_hit = Vec::new();

        for (input, entry) in correction_table::CORRECTION_TABLE.iter() {
            if !matches!(entry.rule, Rule::VarnaVinyasNiyam(_)) {
                continue;
            }
            let expected = entry.correct.split('/').next().unwrap_or(entry.correct);
            let mut pattern_hits = collect_pattern_rule_hits(input);
            pattern_hits.sort_by_key(|h| h.priority);
            suppress_redundant_broad_fallbacks(&mut pattern_hits);
            pattern_hits.dedup_by(rule_hits_equivalent);

            match pattern_hits.first() {
                Some(hit) if hit.prakriya.output == expected => {
                    exact_parity.push((
                        *input,
                        expected,
                        hit.spec_id.unwrap_or("?"),
                        hit.prakriya.steps[0].rule.code(),
                        hit.category,
                    ));
                }
                Some(hit) => {
                    different_output.push((
                        *input,
                        expected,
                        hit.prakriya.output.clone(),
                        hit.spec_id.unwrap_or("?"),
                    ));
                }
                None => no_pattern_hit.push((*input, expected, entry.rule.code())),
            }
        }

        println!("\n=== Exact Pattern Parity ({}) ===", exact_parity.len());
        for (inp, exp, spec, code, cat) in &exact_parity {
            println!("  {inp} -> {exp}  (spec={spec}, rule={code}, cat={cat:?})");
        }
        println!(
            "\n=== Different Pattern Output ({}) ===",
            different_output.len()
        );
        for (inp, exp, got, spec) in &different_output {
            println!("  {inp} -> expected {exp}, pattern got {got} (spec={spec})");
        }
        println!("\n=== No Pattern Hit ({}) ===", no_pattern_hit.len());
        for (inp, exp, code) in &no_pattern_hit {
            println!("  {inp} -> {exp}  (table rule={code})");
        }
    }

    #[test]
    fn derive_fast_path_matches_top_collect_rule_hit() {
        let samples = [
            "",
            "नेपाल",
            "राजनैतिक",
            "बिद्वान",
            "तिथीमीति",
            "सूमार्ग",
            "अभीमान",
            "ऊन्नाइस",
            "कीसान",
            "भाउजु",
            "नेपालि",
            "श्रृङ्गार",
            "पुर्\u{200d}याउने",
            "गल्ति",
        ];
        for word in samples {
            let expected = collect_rule_hits(word)
                .into_iter()
                .next()
                .map(RuleHit::into_prakriya)
                .unwrap_or_else(|| Prakriya::correct(word));
            let actual = derive(word);
            assert_eq!(actual.input, expected.input, "input mismatch for {word}");
            assert_eq!(actual.output, expected.output, "output mismatch for {word}");
            assert_eq!(
                actual.is_correct, expected.is_correct,
                "is_correct mismatch for {word}"
            );
            assert_eq!(
                actual.category, expected.category,
                "category mismatch for {word}"
            );
            assert_eq!(actual.kind, expected.kind, "kind mismatch for {word}");
            assert_eq!(
                step_signatures(&actual.steps),
                step_signatures(&expected.steps),
                "steps mismatch for {word}"
            );
        }
    }

    /// Guard against silent omissions: every known rule ID must be present in the registry.
    /// If you add a new SPEC_* + rule fn in a module, add its ID here — the test will
    /// fail until you also register it in PATTERN_RULES.
    #[test]
    fn all_expected_rule_ids_registered() {
        const EXPECTED_IDS: &[&str] = &[
            // structural
            "struct-shri",
            "struct-panchham",
            // hrasva-dirgha
            "hd-ps-abbreviations",
            "hd-prefix-hrasva",
            "hd-dvi-tri-hrasva",
            "hd-initial-name-hrasva",
            "hd-initial-aagantuk-hrasva",
            "hd-verb-hrasva",
            "hd-suffix-nu",
            "hd-suffix-eli",
            "hd-prefixed-tatsam-dirgha",
            "hd-initial-tatsam-dirgha",
            "hd-su-prefix-preserves-dirgha",
            "hd-suffix-preserves",
            "hd-suffix-family-preserves-dirgha",
            "hd-tadbhav",
            "hd-pronoun",
            "hd-initial-adjective-hrasva",
            "hd-initial-number-hrasva",
            "hd-ps-iya-hrasva-exceptions",
            "hd-initial-avyaya-hrasva",
            "hd-initial-onomatopoeic-hrasva",
            "hd-medial-prefix-hrasva",
            "hd-medial-suffix-hrasva",
            "hd-medial-derived-name-hrasva",
            "hd-medial-underived-name-hrasva",
            "hd-medial-aagantuk-name-hrasva",
            "hd-medial-adjective-hrasva",
            "hd-medial-avyaya-hrasva",
            "hd-medial-onomatopoeic-hrasva",
            "hd-final-ii-suffix-dirgha",
            "hd-reviewed-final-dirgha",
            "hd-final-vati-vi-dirgha",
            "hd-final-adjective-dirgha",
            "hd-final-i-verb-dirgha",
            "hd-dirgha-endings",
            "hd-kinship",
            "hd-final-u-command",
            "hd-final-hrasva-endings",
            "hd-kosha-backed",
            // orthographic
            "ortho-chandrabindu",
            "ortho-competing-spelling",
            "ortho-sibilant",
            "ortho-ri-kri",
            "ortho-ba-va",
            "ortho-halanta",
            "ortho-aadhi-vriddhi",
            "ortho-ya-e",
            "ortho-ksha-chhya",
            "ortho-gya-gyan",
        ];

        let registered: Vec<&str> = crate::runtime::pattern_rules()
            .iter()
            .map(|r| r.spec.id)
            .collect();
        for &id in EXPECTED_IDS {
            assert!(
                registered.contains(&id),
                "Rule '{}' is expected but not registered in PATTERN_RULES",
                id,
            );
        }
        assert_eq!(
            registered.len(),
            EXPECTED_IDS.len(),
            "PATTERN_RULES has {} entries but EXPECTED_IDS has {} — update both when adding rules",
            registered.len(),
            EXPECTED_IDS.len(),
        );
    }
}
