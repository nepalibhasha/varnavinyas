//! Property and census invariants for the orthographic checker pipeline.
//!
//! Fast CI checks:
//!   cargo test -p varnavinyas-eval --test checker_invariants -- --nocapture
//!
//! Full-lexicon release census (~209K words + ~131K headwords + 10K inflected matrix):
//!   cargo test -p varnavinyas-eval --release --test checker_invariants full_lexicon_invariant_census -- --ignored --nocapture

use std::collections::{BTreeMap, HashSet};
use std::time::Instant;
use varnavinyas_kosha::{
    Kosha, kosha,
    part_of_speech::{is_noun, is_verb},
};
use varnavinyas_parikshak::{DiagnosticKind, check_text, check_word};

const INFLECTIONS: &[&str] = &["को", "का", "मा", "ले", "बाट", "सम्म", "हरू"];
const REVIEWED_INFLECTIONS: &[&str] = &["को", "का", "की", "मा", "ले", "लाई", "बाट", "सम्म", "हरू"];
const CENSUS_INFLECTIONS: &[&str] = &["को", "मा", "ले", "बाट", "सम्म"];
const TITLE_NAME_SUFFIXES: &[&str] =
    &["जिल्ला", "ताल", "नदी", "जाति", "समाज", "वर्ग", "धर्म", "महिना"];
const RISKY_ENDINGS: &[&str] = &[
    "का", "की", "को", "मा", "ले", "त", "नि", "रे", "पो", "ति", "रि", "लि", "सी", "मी", "री", "ली",
];
const REVIEWED_INFLECTION_PAIRS: &[(&str, &str)] = &[
    ("संज्वर", "सञ्ज्वर"),
    ("अधोविन्दु", "अधोबिन्दु"),
    ("आइतवार", "आइतबार"),
    ("अवरोधविना", "अवरोधबिना"),
    ("अण्डा", "अन्डा"),
    ("संन्यस्त", "सन्न्यस्त"),
    ("अहंभाव", "अहम्भाव"),
    ("किंपुरुष", "किम्पुरुष"),
    ("छर्लङ्ग", "छर्लङ"),
    ("अधिकरणिक", "आधिकरणिक"),
    ("अढाई", "अढाइ"),
    ("अबीर", "अबिर"),
    ("औषधि", "औषधी"),
    ("आवलि", "आवली"),
    ("थारु", "थारू"),
    ("दूध", "दुध"),
    ("ठूलो", "ठुलो"),
    ("अगाडी", "अगाडि"),
    ("बधू", "वधू"),
    ("ग्यान", "ज्ञान"),
    ("छेत्र", "क्षेत्र"),
    ("कोट्", "कोट"),
    ("दैनीकी", "दैनिकी"),
    ("मिठाई", "मिठाइ"),
    ("पुस्तीका", "पुस्तिका"),
    ("बर्ष", "वर्ष"),
    ("किर्कौंला", "किर्कौँला"),
];

#[derive(Debug, Clone)]
struct GoldPair {
    table: String,
    incorrect: String,
    correct: String,
}

#[derive(Debug, Clone)]
struct StepFix {
    next: String,
    category: &'static str,
    rule_code: String,
}

#[derive(Debug, Default)]
struct CategoryBucket {
    count: usize,
    samples: Vec<String>,
}

/// Attach a suffix the way the checker writes it: a halanta stem keeps its shape
/// with ZWNJ before a विभक्ति or `हरू`. The rule covers neither the postposition
/// `सम्म` nor the conjunction `अर्थात्`, which takes no विभक्ति in real text.
fn attach_suffix(stem: &str, suffix: &str) -> String {
    let joiner = if stem.ends_with('्') && stem != "अर्थात्" && suffix != "सम्म"
    {
        "\u{200c}"
    } else {
        ""
    };
    format!("{stem}{joiner}{suffix}")
}

fn load_single_word_gold_pairs() -> Vec<GoldPair> {
    let raw = include_str!("../../../docs/tests/gold.toml");
    let root: toml::Value = toml::from_str(raw).expect("gold.toml must parse");
    let mut pairs = Vec::new();

    for (table, value) in root.as_table().expect("gold.toml root must be a table") {
        if table == "paragraph_correction" {
            continue;
        }
        let Some(entries) = value.as_array() else {
            continue;
        };
        for entry in entries {
            let Some(incorrect) = entry.get("incorrect").and_then(toml::Value::as_str) else {
                continue;
            };
            let Some(correct) = entry.get("correct").and_then(toml::Value::as_str) else {
                continue;
            };
            if !incorrect.chars().any(char::is_whitespace)
                && !correct.chars().any(char::is_whitespace)
            {
                pairs.push(GoldPair {
                    table: table.clone(),
                    incorrect: incorrect.to_string(),
                    correct: correct.to_string(),
                });
            }
        }
    }

    pairs
}

fn load_single_word_headwords() -> Vec<&'static str> {
    include_str!("../../../data/headwords.tsv")
        .lines()
        .filter_map(|line| {
            let hw = line.split('\t').next()?.trim();
            (!hw.is_empty() && !hw.chars().any(char::is_whitespace)).then_some(hw)
        })
        .collect()
}

fn load_single_word_words() -> Vec<&'static str> {
    include_str!("../../../data/words.txt")
        .lines()
        .filter_map(|line| {
            let w = line.trim();
            (!w.is_empty() && !w.chars().any(char::is_whitespace)).then_some(w)
        })
        .collect()
}

fn collect_tsv_joins(raw: &str, out: &mut HashSet<String>) {
    for line in raw.lines().skip(1) {
        let mut cols = line.split('\t');
        let Some(left) = cols.next().map(str::trim) else {
            continue;
        };
        let Some(right) = cols.next().map(str::trim) else {
            continue;
        };
        if !left.is_empty() && !right.is_empty() {
            out.insert(format!("{left}{right}"));
        }
    }
}

fn load_reviewed_spacing_joins() -> HashSet<String> {
    let mut joins = HashSet::new();
    collect_tsv_joins(
        include_str!("../../../data/rule_inventories/title_name_spacing.tsv"),
        &mut joins,
    );
    collect_tsv_joins(
        include_str!("../../../data/rule_inventories/institutional_spacing.tsv"),
        &mut joins,
    );
    joins
}

fn step_check_word(word: &str) -> Option<StepFix> {
    let d = check_word(word)?;
    if matches!(d.kind, DiagnosticKind::Ambiguous) || d.correction == word {
        return None;
    }
    Some(StepFix {
        next: d.correction,
        category: d.category.as_code(),
        rule_code: d.rule.code().to_string(),
    })
}

fn step_check_text(text: &str) -> Option<StepFix> {
    let diags = check_text(text);
    let mut applicable: Vec<_> = diags
        .into_iter()
        .filter(|d| !matches!(d.kind, DiagnosticKind::Ambiguous) && d.correction != d.incorrect)
        .collect();
    if applicable.is_empty() {
        return None;
    }

    applicable.sort_by(|a, b| {
        b.span
            .0
            .cmp(&a.span.0)
            .then_with(|| b.span.1.cmp(&a.span.1))
    });
    let first_cat = applicable[0].category.as_code();
    let first_rule = applicable[0].rule.code().to_string();

    let mut rewritten = text.to_string();
    let mut prev_start = usize::MAX;
    for d in applicable {
        if d.span.1 > prev_start || d.span.1 > rewritten.len() || d.span.0 > d.span.1 {
            continue;
        }
        if !rewritten.is_char_boundary(d.span.0) || !rewritten.is_char_boundary(d.span.1) {
            continue;
        }
        rewritten.replace_range(d.span.0..d.span.1, &d.correction);
        prev_start = d.span.0;
    }

    (rewritten != text).then_some(StepFix {
        next: rewritten,
        category: first_cat,
        rule_code: first_rule,
    })
}

fn strided_indices(len: usize, max_count: usize) -> Vec<usize> {
    if len <= max_count {
        return (0..len).collect();
    }
    let step = len as f64 / max_count as f64;
    (0..max_count)
        .map(|i| ((i as f64) * step) as usize)
        .collect()
}

fn record_bucket(
    map: &mut BTreeMap<(&'static str, String), CategoryBucket>,
    fix: &StepFix,
    input: &str,
) {
    let entry = map
        .entry((fix.category, fix.rule_code.clone()))
        .or_default();
    entry.count += 1;
    if entry.samples.len() < 5 {
        entry.samples.push(format!("{input} -> {}", fix.next));
    }
}

fn print_bucket_summary(title: &str, map: &BTreeMap<(&'static str, String), CategoryBucket>) {
    let total: usize = map.values().map(|b| b.count).sum();
    println!("\n=== {title} (total={total}) ===");
    let mut rows: Vec<_> = map.iter().collect();
    rows.sort_by(|a, b| b.1.count.cmp(&a.1.count));
    for ((cat, rule), bucket) in rows {
        println!(
            "  {:<14} {:<30} {:>6}  e.g. {}",
            cat,
            rule,
            bucket.count,
            bucket.samples.join(", ")
        );
    }
}

fn is_non_prefix_noun_headword(word: &str, lex: &Kosha) -> bool {
    lex.lookup(word)
        .is_some_and(|e| is_noun(e.pos) && !e.pos.starts_with("उपसर्ग"))
}

// Exact documented inflection gaps in docs/tests/gold.toml so any regression or
// newly closed gap fails CI instead of drifting silently.
const EXPECTED_GOLD_INFLECTION_GAPS: &[(&str, &str)] = &[
    // मुख्याइँ is absent from words.txt/headwords.tsv, so unattested stem detachment skips it.
    ("मुख्याई", "को"),
    ("मुख्याई", "का"),
    ("मुख्याई", "मा"),
    ("मुख्याई", "ले"),
    ("मुख्याई", "बाट"),
    ("मुख्याई", "सम्म"),
    ("मुख्याई", "हरू"),
    // फाउन्डेसन is absent from words.txt/headwords.tsv, so unattested stem detachment skips it.
    ("फाउण्डेसन", "को"),
    ("फाउण्डेसन", "का"),
    ("फाउण्डेसन", "मा"),
    ("फाउण्डेसन", "ले"),
    ("फाउण्डेसन", "बाट"),
    ("फाउण्डेसन", "सम्म"),
    ("फाउण्डेसन", "हरू"),
    // Attested in words.txt; resolve_inflected_word excludes Halanta stems.
    ("संसद", "को"),
    ("संसद", "का"),
    ("संसद", "मा"),
    // PS-Saisanik-7(क)-तिर्यक् intentionally overrides to स्वीकार्नामा/स्वीकार्नाले.
    ("स्वीकार्नु", "मा"),
    ("स्वीकार्नु", "ले"),
];

#[test]
fn gold_bare_and_inflected_idempotency() {
    let pairs = load_single_word_gold_pairs();
    let expected_gaps: HashSet<(&str, &str)> =
        EXPECTED_GOLD_INFLECTION_GAPS.iter().copied().collect();
    let mut known_or_new_word_cycles = Vec::new();
    let mut text_cycles = Vec::new();
    let mut bare_non_idempotent = Vec::new();
    let mut inflected_correct_flags = BTreeMap::new();
    let mut inflected_incorrect_total = 0usize;
    let mut inflected_incorrect_detected = 0usize;
    let mut inflected_incorrect_missed = Vec::new();
    let mut observed_missed_keys: HashSet<(String, String)> = HashSet::new();
    let mut unexpected_misses = Vec::new();

    for pair in &pairs {
        assert!(
            step_check_word(&pair.correct).is_none(),
            "Gold correct form flagged by check_word: {} ({})",
            pair.correct,
            pair.table
        );

        if let Some(first) = step_check_word(&pair.incorrect) {
            if let Some(second) = step_check_word(&first.next) {
                bare_non_idempotent.push(format!(
                    "{} -> {} -> {} ({}/{})",
                    pair.incorrect, first.next, second.next, first.rule_code, second.rule_code
                ));
            }
        }

        for suffix in INFLECTIONS {
            let inf_correct = attach_suffix(&pair.correct, suffix);
            if let Some(fix) = step_check_word(&inf_correct) {
                record_bucket(&mut inflected_correct_flags, &fix, &inf_correct);
                if let Some(second) = step_check_word(&fix.next) {
                    if second.next == inf_correct {
                        known_or_new_word_cycles.push((inf_correct.clone(), fix.next.clone()));
                    }
                }
                if let Some(tfix) = step_check_text(&inf_correct) {
                    if let Some(tsecond) = step_check_text(&tfix.next) {
                        if tsecond.next == inf_correct {
                            text_cycles.push((inf_correct.clone(), tfix.next.clone()));
                        }
                    }
                }
            }

            let inf_incorrect = format!("{}{}", pair.incorrect, suffix);
            let expected = attach_suffix(&pair.correct, suffix);
            inflected_incorrect_total += 1;
            if let Some(fix) = step_check_word(&inf_incorrect) {
                let matches_expected = pair
                    .correct
                    .split('/')
                    .any(|alt| fix.next == attach_suffix(alt, suffix));
                if matches_expected {
                    inflected_incorrect_detected += 1;
                } else {
                    let detail = format!(
                        "{}:{} -> {} (expected {expected})",
                        pair.incorrect, suffix, fix.next
                    );
                    if !expected_gaps.contains(&(pair.incorrect.as_str(), *suffix)) {
                        unexpected_misses.push(detail.clone());
                    }
                    observed_missed_keys.insert((pair.incorrect.clone(), (*suffix).to_string()));
                    inflected_incorrect_missed.push(detail);
                }
                if let Some(second) = step_check_word(&fix.next) {
                    if second.next == inf_incorrect {
                        known_or_new_word_cycles.push((inf_incorrect.clone(), fix.next.clone()));
                    }
                }
            } else {
                let detail = format!("{}:{} -> (none, exp {expected})", pair.incorrect, suffix);
                if !expected_gaps.contains(&(pair.incorrect.as_str(), *suffix)) {
                    unexpected_misses.push(detail.clone());
                }
                observed_missed_keys.insert((pair.incorrect.clone(), (*suffix).to_string()));
                inflected_incorrect_missed.push(detail);
            }
        }
    }

    let stale_exceptions: Vec<_> = EXPECTED_GOLD_INFLECTION_GAPS
        .iter()
        .copied()
        .filter(|&(inc, sfx)| !observed_missed_keys.contains(&(inc.to_string(), sfx.to_string())))
        .collect();

    println!(
        "\n[gold_bare_and_inflected_idempotency] pairs={} inflected_incorrect={}/{} ({:.1}%)",
        pairs.len(),
        inflected_incorrect_detected,
        inflected_incorrect_total,
        (inflected_incorrect_detected as f64 / inflected_incorrect_total.max(1) as f64) * 100.0
    );
    if !inflected_incorrect_missed.is_empty() {
        println!(
            "  Documented missed/mismatch inflected incorrect ({}): {}",
            inflected_incorrect_missed.len(),
            inflected_incorrect_missed.join(" | ")
        );
    }
    print_bucket_summary("Gold correct+suffix flags", &inflected_correct_flags);
    if !known_or_new_word_cycles.is_empty() {
        println!("  Word cycles found: {known_or_new_word_cycles:?}");
    }

    assert!(
        bare_non_idempotent.is_empty(),
        "Gold bare incorrect corrections must be 1-step idempotent: {bare_non_idempotent:?}"
    );

    assert!(
        known_or_new_word_cycles.is_empty() && text_cycles.is_empty(),
        "Gold inflection cycles detected: word={known_or_new_word_cycles:?}, text={text_cycles:?}"
    );

    assert!(
        unexpected_misses.is_empty(),
        "Unexpected gold inflected misses/mismatches detected: {unexpected_misses:?}"
    );

    assert!(
        stale_exceptions.is_empty(),
        "Remove newly passing entries from EXPECTED_GOLD_INFLECTION_GAPS: {stale_exceptions:?}"
    );
}

#[test]
fn reviewed_correction_pairs_propagate_across_inflections() {
    let mut failures = Vec::new();
    let mut checked = 0usize;

    let mut check_pair = |incorrect: &str, expected: &str| {
        checked += 1;
        match check_word(incorrect) {
            Some(diag) if !matches!(diag.kind, DiagnosticKind::Ambiguous) => {
                if diag.correction != expected {
                    failures.push(format!(
                        "{incorrect} -> {} (expected {expected})",
                        diag.correction
                    ));
                } else if let Some(second) = step_check_word(expected) {
                    failures.push(format!(
                        "{incorrect} -> {expected} is not 1-step idempotent: {expected} -> {}",
                        second.next
                    ));
                }
            }
            Some(diag) => failures.push(format!(
                "{incorrect} produced ambiguous suggestion {} (expected definitive {expected})",
                diag.correction
            )),
            None => failures.push(format!("{incorrect} -> None (expected {expected})")),
        }
    };

    for &(bare_incorrect, bare_expected) in REVIEWED_INFLECTION_PAIRS {
        check_pair(bare_incorrect, bare_expected);
        for &suffix in REVIEWED_INFLECTIONS {
            let inf_incorrect = format!("{bare_incorrect}{suffix}");
            let inf_expected = format!("{bare_expected}{suffix}");
            check_pair(&inf_incorrect, &inf_expected);
        }
    }

    check_pair("संज्वरद्वारा", "सञ्ज्वरद्वारा");

    println!(
        "\n[reviewed_correction_pairs_propagate_across_inflections] checked_forms={checked} failures={}",
        failures.len()
    );
    assert!(
        failures.is_empty(),
        "Reviewed correction pairs failed inflection propagation or idempotency: {failures:?}"
    );
}

#[test]
fn non_verb_nu_noun_headwords_never_trigger_tiryak() {
    let lex = kosha();
    let headwords = load_single_word_headwords();
    let mut violations = Vec::new();
    let mut checked = 0usize;

    for &hw in &headwords {
        if !hw.ends_with("नु") {
            continue;
        }
        let Some(entry) = lex.lookup(hw) else {
            continue;
        };
        if is_verb(entry.pos) || entry.pos.contains("टुक्का") {
            continue;
        }
        for sfx in ["मा", "ले"] {
            let form = format!("{hw}{sfx}");
            checked += 1;
            if let Some(diag) = check_word(&form) {
                if diag.rule.code() == "PS-Saisanik-7(क)-तिर्यक्" {
                    violations.push(format!("{form} -> {} ({})", diag.correction, entry.pos));
                }
            }
        }
    }

    println!(
        "\n[non_verb_nu_noun_headwords_never_trigger_tiryak] checked_forms={checked} violations={}",
        violations.len()
    );
    assert!(
        violations.is_empty(),
        "Non-verb -नु headwords triggered tiryak: {violations:?}"
    );
}

#[test]
fn attested_title_name_compound_headwords_stay_unsplit() {
    let lex = kosha();
    let reviewed = load_reviewed_spacing_joins();
    let headwords = load_single_word_headwords();

    let mut forms = Vec::new();
    for &hw in &headwords {
        if reviewed.contains(hw) || !is_non_prefix_noun_headword(hw, lex) {
            continue;
        }
        if !TITLE_NAME_SUFFIXES.iter().any(|sfx| hw.ends_with(sfx)) {
            continue;
        }
        forms.push(hw.to_string());
        forms.push(format!("{hw}को"));
        forms.push(format!("{hw}मा"));
    }

    let mut splits = Vec::new();
    for chunk in forms.chunks(25) {
        let sentence = chunk.join(" । ");
        for d in check_text(&sentence) {
            if d.correction.chars().any(char::is_whitespace) {
                splits.push(format!(
                    "{} -> {} ({})",
                    d.incorrect,
                    d.correction,
                    d.rule.code()
                ));
            }
        }
    }

    println!(
        "\n[attested_title_name_compound_headwords_stay_unsplit] checked_forms={}",
        forms.len()
    );
    assert!(
        splits.is_empty(),
        "Attested title-name compound noun headwords must not split: {splits:?}"
    );
}

#[test]
fn risky_clean_headwords_inflection_stability() {
    let headwords = load_single_word_headwords();
    let mut sample = Vec::new();

    for &ending in RISKY_ENDINGS {
        let candidates: Vec<&str> = headwords
            .iter()
            .copied()
            .filter(|hw| hw.ends_with(ending) && *hw != ending && check_word(hw).is_none())
            .collect();
        for idx in strided_indices(candidates.len(), 20) {
            sample.push(candidates[idx]);
        }
    }

    let mut word_flags = BTreeMap::new();
    let mut cycles = Vec::new();
    let mut non_idempotent = Vec::new();

    for &hw in &sample {
        for suffix in INFLECTIONS {
            let form = format!("{hw}{suffix}");
            if let Some(fix) = step_check_word(&form) {
                record_bucket(&mut word_flags, &fix, &form);
                if let Some(second) = step_check_word(&fix.next) {
                    if second.next == form {
                        cycles.push(format!("word:{form} <-> {}", fix.next));
                    } else if non_idempotent.len() < 20 {
                        non_idempotent
                            .push(format!("word:{form} -> {} -> {}", fix.next, second.next));
                    }
                }
                if let Some(tfix) = step_check_text(&form) {
                    if let Some(tsecond) = step_check_text(&tfix.next) {
                        if tsecond.next == form {
                            cycles.push(format!("text:{form} <-> {}", tfix.next));
                        }
                    }
                }
            }
        }
    }

    println!(
        "\n[risky_clean_headwords_inflection_stability] clean_headwords={} inflected_forms={}",
        sample.len(),
        sample.len() * INFLECTIONS.len()
    );
    print_bucket_summary("Risky clean headwords+suffix (check_word)", &word_flags);
    if !non_idempotent.is_empty() {
        println!(
            "  Sample non-idempotent chains: {}",
            non_idempotent.join(" | ")
        );
    }

    assert!(
        cycles.is_empty(),
        "2-step correction cycles found on clean inflected headwords: {cycles:?}"
    );
}

#[test]
fn words_txt_strided_idempotency_and_census() {
    let lex = kosha();
    let words = load_single_word_words();
    let non_headwords: Vec<&str> = words
        .into_iter()
        .filter(|w| lex.lookup(w).is_none())
        .collect();
    let sample_indices = strided_indices(non_headwords.len(), 3_000);
    let text_sample_indices = strided_indices(non_headwords.len(), 250);

    let mut word_flags = BTreeMap::new();
    let mut text_flags = BTreeMap::new();
    let mut cycles = Vec::new();
    let mut non_idempotent = 0usize;

    for idx in &sample_indices {
        let w = non_headwords[*idx];
        if let Some(fix) = step_check_word(w) {
            record_bucket(&mut word_flags, &fix, w);
            if let Some(second) = step_check_word(&fix.next) {
                if second.next == w {
                    cycles.push((w.to_string(), fix.next.clone()));
                } else {
                    non_idempotent += 1;
                }
            }
        }
    }

    for idx in &text_sample_indices {
        let w = non_headwords[*idx];
        if let Some(fix) = step_check_text(w) {
            record_bucket(&mut text_flags, &fix, w);
            if let Some(second) = step_check_text(&fix.next) {
                if second.next == w {
                    cycles.push((format!("text:{w}"), fix.next.clone()));
                }
            }
        }
    }

    println!(
        "\n[words_txt_strided_idempotency_and_census] word_sample={} text_sample={} / {}",
        sample_indices.len(),
        text_sample_indices.len(),
        non_headwords.len()
    );
    print_bucket_summary("words.txt \\ headwords sample (check_word)", &word_flags);
    print_bucket_summary(
        "words.txt \\ headwords 250-sample (check_text)",
        &text_flags,
    );
    println!("  non_idempotent_word_chains={non_idempotent}");
    if !cycles.is_empty() {
        println!("  Cycles found in sample: {cycles:?}");
    }

    assert!(
        cycles.is_empty(),
        "2-step correction cycles found in words.txt sample: {cycles:?}"
    );
}

#[test]
#[ignore = "full ~209K lexicon + ~131K headwords census; run with --release -- --ignored --nocapture"]
fn full_lexicon_invariant_census() {
    let start = Instant::now();
    let lex = kosha();
    let words = load_single_word_words();
    let headwords = load_single_word_headwords();

    // 1. Scan all words.txt entries under check_word (and verify check_text on flagged cycles).
    let mut words_non_hw_word_flags = BTreeMap::new();
    let mut hw_word_flags = BTreeMap::new();
    let mut flagged_headwords: Vec<(String, String)> = Vec::new();
    let mut word_cycles = Vec::new();
    let mut word_cycle_total = 0usize;
    let mut non_idempotent = Vec::new();
    let mut non_idempotent_total = 0usize;

    for &w in &words {
        let is_hw = lex.lookup(w).is_some();
        if let Some(fix) = step_check_word(w) {
            if is_hw {
                record_bucket(&mut hw_word_flags, &fix, w);
                flagged_headwords.push((w.to_string(), fix.next.clone()));
            } else {
                record_bucket(&mut words_non_hw_word_flags, &fix, w);
            }
            if let Some(second) = step_check_word(&fix.next) {
                if second.next == w {
                    word_cycle_total += 1;
                    if word_cycles.len() < 50 {
                        word_cycles.push(format!(
                            "{w} ({}/{}) <-> {} ({}/{})",
                            fix.category,
                            fix.rule_code,
                            fix.next,
                            second.category,
                            second.rule_code
                        ));
                    }
                } else {
                    non_idempotent_total += 1;
                    if non_idempotent.len() < 30 {
                        non_idempotent.push(format!(
                            "{w} ({}) -> {} ({}) -> {} ({})",
                            fix.rule_code, fix.next, second.rule_code, second.next, fix.category
                        ));
                    }
                }
            }
        }
    }

    // 2. Scan strided 5,000 non-headword words.txt entries under check_text.
    let non_headwords: Vec<&str> = words
        .iter()
        .copied()
        .filter(|w| lex.lookup(w).is_none())
        .collect();
    let mut words_non_hw_text_flags = BTreeMap::new();
    let mut text_cycles = Vec::new();
    let mut text_cycle_total = 0usize;
    for idx in strided_indices(non_headwords.len(), 5_000) {
        let w = non_headwords[idx];
        if let Some(fix) = step_check_text(w) {
            record_bucket(&mut words_non_hw_text_flags, &fix, w);
            if let Some(second) = step_check_text(&fix.next) {
                if second.next == w {
                    text_cycle_total += 1;
                    if text_cycles.len() < 50 {
                        text_cycles.push(format!(
                            "{w} ({}/{}) <-> {} ({}/{})",
                            fix.category,
                            fix.rule_code,
                            fix.next,
                            second.category,
                            second.rule_code
                        ));
                    }
                }
            }
        }
    }

    // 3. Scan strided 2,000 clean headwords x CENSUS_INFLECTIONS (10,000 inflected forms)
    //    for spurious flags/cycles, and scan ALL bare-flagged headwords across CENSUS_INFLECTIONS.
    let hw_indices = strided_indices(headwords.len(), 2_000);
    let mut clean_inf_word_flags = BTreeMap::new();
    let mut inf_cycles = Vec::new();
    let mut inf_cycle_total = 0usize;

    for idx in hw_indices {
        let hw = headwords[idx];
        if step_check_word(hw).is_some() {
            continue;
        }
        for suffix in CENSUS_INFLECTIONS {
            let form = format!("{hw}{suffix}");
            if let Some(fix) = step_check_word(&form) {
                record_bucket(&mut clean_inf_word_flags, &fix, &form);
                if let Some(second) = step_check_word(&fix.next) {
                    if second.next == form {
                        inf_cycle_total += 1;
                        if inf_cycles.len() < 50 {
                            inf_cycles.push(format!(
                                "{form} ({}/{}) <-> {} ({}/{})",
                                fix.category,
                                fix.rule_code,
                                fix.next,
                                second.category,
                                second.rule_code
                            ));
                        }
                    }
                }
            }
        }
    }

    let mut bare_inf_propagated = 0usize;
    let mut bare_inf_total = 0usize;
    let mut propagation_gaps = Vec::new();
    for (hw, expected_bare) in &flagged_headwords {
        for suffix in CENSUS_INFLECTIONS {
            let form = format!("{hw}{suffix}");
            bare_inf_total += 1;
            let expected = format!("{expected_bare}{suffix}");
            match step_check_word(&form) {
                Some(inf_fix) => {
                    if inf_fix.next == expected {
                        bare_inf_propagated += 1;
                    } else {
                        propagation_gaps.push(format!(
                            "{hw} -> {expected_bare} | {form} -> {} (exp {expected})",
                            inf_fix.next
                        ));
                    }
                    if let Some(second) = step_check_word(&inf_fix.next) {
                        if second.next == form {
                            inf_cycle_total += 1;
                            if inf_cycles.len() < 50 {
                                inf_cycles.push(format!(
                                    "{form} ({}/{}) <-> {} ({}/{})",
                                    inf_fix.category,
                                    inf_fix.rule_code,
                                    inf_fix.next,
                                    second.category,
                                    second.rule_code
                                ));
                            }
                        }
                    }
                }
                None => {
                    propagation_gaps.push(format!(
                        "{hw} -> {expected_bare} | {form} -> NONE (exp {expected})"
                    ));
                }
            }
        }
    }

    println!(
        "\n=== FULL LEXICON INVARIANT CENSUS ({:.2}s) ===",
        start.elapsed().as_secs_f64()
    );
    println!(
        "Scanned check_word(words.txt={}) | check_text(5K sample) | headwords={} | inflection sample={} forms",
        words.len(),
        headwords.len(),
        2_000 * CENSUS_INFLECTIONS.len()
    );
    println!(
        "2-step cycles: check_word(words.txt)={word_cycle_total} check_text(5K)={text_cycle_total} inflected(10K+flagged)={inf_cycle_total}"
    );
    for c in &word_cycles {
        println!("  [word-cycle] {c}");
    }
    for c in &text_cycles {
        println!("  [text-cycle] {c}");
    }
    for c in &inf_cycles {
        println!("  [inf-cycle]  {c}");
    }

    println!("Non-idempotent 2-step chains in words.txt: {non_idempotent_total}");
    for chain in &non_idempotent {
        println!("  [2-step] {chain}");
    }

    print_bucket_summary("Headwords flagged by check_word", &hw_word_flags);
    print_bucket_summary(
        "words.txt \\ headwords flagged by check_word",
        &words_non_hw_word_flags,
    );
    print_bucket_summary(
        "words.txt \\ headwords 5K sample flagged by check_text",
        &words_non_hw_text_flags,
    );
    print_bucket_summary(
        "Clean headword 2K sample + suffix flagged by check_word",
        &clean_inf_word_flags,
    );
    println!(
        "\nAll bare-flagged headwords: {} | inflections propagated: {bare_inf_propagated}/{bare_inf_total} (gaps={})",
        flagged_headwords.len(),
        propagation_gaps.len()
    );
    for gap in &propagation_gaps {
        println!("  [prop-gap] {gap}");
    }
}
