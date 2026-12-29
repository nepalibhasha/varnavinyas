//! Sandhi split evaluation against all headwords.
//!
//! Tests the morphology-first sandhi pipeline:
//! 1. Recover a conservative stem via shabda::best_analysis(), as in the inspector
//! 2. Attempt sandhi splitting on that supported root (or the original word)
//! 3. Guard: roots < 3 aksharas are skipped (atomic stems)
//! 4. Guard: each split part must have >= 2 aksharas
//!
//! Run: cargo test -p varnavinyas-eval --test sandhi_eval -- --nocapture

use varnavinyas_akshar::split_aksharas;
use varnavinyas_kosha::kosha;
use varnavinyas_sandhi::{split as sandhi_split, split_best as sandhi_split_best};
use varnavinyas_shabda::best_analysis;

/// Known correct sandhi splits (word → expected left + right).
const EXPECTED_SPLITS: &[(&str, &str, &str)] = &[
    ("अत्यधिक", "अति", "अधिक"),
    ("अत्याचार", "अति", "आचार"),
    ("अत्यन्त", "अति", "अन्त"),
    ("परोपकार", "पर", "उपकार"),
    ("सूर्योदय", "सूर्य", "उदय"),
    ("देवेन्द्र", "देव", "इन्द्र"),
    ("हिमालय", "हिम", "आलय"),
    ("विद्यार्थी", "विद्या", "अर्थी"),
    ("महोत्सव", "मह", "उत्सव"),
    ("नरेन्द्र", "नर", "इन्द्र"),
];

/// Words that must NOT produce any sandhi split.
const NO_SPLIT_EXPECTED: &[&str] = &[
    "राम",   // name (2 aksharas, atomic)
    "काम",   // noun (2 aksharas)
    "नाम",   // noun (2 aksharas)
    "आम",    // noun (< 3 aksharas)
    "देश",    // noun (2 aksharas)
    "प्रेम",   // noun (2 aksharas)
    "नेपाल",  // name
    "रामसँग", // after stripping सँग, root=राम (2 aksharas)
];

/// Lexicalized forms that may admit mechanical reconstructions but should not
/// produce a promoted "safe" split.
const NO_SAFE_SPLIT_EXPECTED: &[&str] = &["नेपाली", "नेपाल"];

/// Run sandhi split using the morphology-first pipeline.
fn pipeline_split(word: &str) -> Vec<(String, String)> {
    let root = supported_root(word);
    sandhi_split(&root)
        .into_iter()
        .map(|c| (c.left, c.right))
        .collect()
}

fn supported_root(word: &str) -> String {
    best_analysis(word)
        .map(|analysis| analysis.root)
        .unwrap_or_else(|| word.to_string())
}

#[test]
fn supported_root_preserves_lexical_vowels_and_detaches_outer_case_markers() {
    for word in ["विद्यार्थी", "फर्सी", "कखगघङी"] {
        assert_eq!(supported_root(word), word);
    }
    assert_eq!(supported_root("विद्यार्थीको"), "विद्यार्थी");
    assert_eq!(supported_root("रामसँग"), "राम");
    assert!(
        pipeline_split("विद्यार्थीको")
            .iter()
            .any(|(l, r)| l == "विद्या" && r == "अर्थी")
    );
    assert!(pipeline_split("कखगघङी").is_empty());
}

#[test]
fn known_correct_splits_found() {
    let mut found = 0;
    let mut missed = Vec::new();

    for &(word, exp_left, exp_right) in EXPECTED_SPLITS {
        let results = pipeline_split(word);
        let has_match = results.iter().any(|(l, r)| l == exp_left && r == exp_right);
        if has_match {
            found += 1;
            println!("  ✓ {} → {} + {}", word, exp_left, exp_right);
        } else {
            missed.push((word, exp_left, exp_right, results));
            println!(
                "  ✗ {} → expected {} + {} but got {:?}",
                word,
                exp_left,
                exp_right,
                pipeline_split(word)
            );
        }
    }

    println!("\nKnown splits: {}/{} found", found, EXPECTED_SPLITS.len());
    assert!(
        missed.is_empty(),
        "Expected sandhi pairs missing: {:?}",
        missed
    );
}

#[test]
fn no_split_words_are_clean() {
    let mut failures = Vec::new();

    for &word in NO_SPLIT_EXPECTED {
        let results = pipeline_split(word);
        if results.is_empty() {
            println!("  ✓ {} → no split (correct)", word);
        } else {
            println!("  ✗ {} → unexpected split: {:?}", word, results);
            failures.push((word, results));
        }
    }

    assert!(
        failures.is_empty(),
        "Words that should NOT split produced results: {:?}",
        failures
    );
}

#[test]
fn lexicalized_words_have_no_safe_split() {
    let mut failures = Vec::new();

    for &word in NO_SAFE_SPLIT_EXPECTED {
        let best = sandhi_split_best(word);
        if best.is_none() {
            println!("  ✓ {} → no safe split (correct)", word);
        } else {
            println!("  ✗ {} → unexpected safe split: {:?}", word, best);
            failures.push((word, best));
        }
    }

    assert!(
        failures.is_empty(),
        "Lexicalized words that should not have safe splits produced one: {:?}",
        failures
    );
}

/// Census across all ~131K headwords in `data/headwords.tsv`.
/// Ignored by default because scanning all headwords in debug mode takes minutes;
/// run explicitly with `cargo test -p varnavinyas-eval --release --test sandhi_eval headword_sandhi_census -- --ignored --nocapture`.
#[test]
#[ignore = "slow census over all ~131K headwords; run with --ignored (preferably --release)"]
fn headword_sandhi_census() {
    // This unlabeled corpus measures split activity, not false-positive rate.
    let lex = kosha();

    // We'll read headwords directly from the data
    let data = include_str!("../../../data/headwords.tsv");
    let words: Vec<&str> = data
        .lines()
        .filter_map(|line| {
            let word = line.split('\t').next()?.trim();
            if word.is_empty() { None } else { Some(word) }
        })
        .collect();

    let total = words.len();
    let mut split_count = 0;
    let mut split_words: Vec<(&str, Vec<(String, String)>)> = Vec::new();
    let mut short_skipped = 0;

    for &word in &words {
        let aksharas = split_aksharas(word).len();
        if aksharas < 3 {
            short_skipped += 1;
            continue;
        }

        let root = supported_root(word);
        let results: Vec<(String, String)> = sandhi_split(&root)
            .into_iter()
            .map(|c| (c.left, c.right))
            .collect();

        if !results.is_empty() {
            split_count += 1;
            split_words.push((word, results));
        }
    }

    println!("\n=== Sandhi Split Census ===");
    println!("Total headwords:      {}", total);
    println!("Skipped (< 3 akshar): {}", short_skipped);
    println!("Attempted:            {}", total - short_skipped);
    println!("Produced splits:      {}", split_count);
    println!(
        "Split rate:           {:.1}%",
        (split_count as f64 / (total - short_skipped) as f64) * 100.0
    );

    // Print first 50 splits for manual review
    println!("\n--- Sample splits (first 50) ---");
    for (i, (word, splits)) in split_words.iter().take(50).enumerate() {
        let split_strs: Vec<String> = splits
            .iter()
            .map(|(l, r)| format!("{} + {}", l, r))
            .collect();
        println!("  {:>3}. {} → {}", i + 1, word, split_strs.join(" | "));
    }

    // Print POS distribution of split words
    println!("\n--- POS distribution of split words ---");
    let mut pos_counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for (word, _) in &split_words {
        let pos = lex
            .lookup(word)
            .map(|e| {
                // Extract just the POS label (before any [bracket] tags)
                let p = e.pos.trim();
                // Take the part after any [...] tag
                let clean = if let Some(idx) = p.rfind(']') {
                    p[idx + 1..].trim()
                } else {
                    p
                };
                if clean.is_empty() {
                    p.to_string()
                } else {
                    clean.to_string()
                }
            })
            .unwrap_or_else(|| "unknown".to_string());
        *pos_counts.entry(pos).or_default() += 1;
    }
    let mut pos_sorted: Vec<_> = pos_counts.into_iter().collect();
    pos_sorted.sort_by_key(|row| std::cmp::Reverse(row.1));
    for (pos, count) in &pos_sorted {
        println!("  {:<20} {}", pos, count);
    }

    // Sanity: split rate should be modest (< 15% of attempted words)
    let attempted = total - short_skipped;
    let rate = split_count as f64 / attempted as f64;
    println!("\nSplit rate: {:.1}% (threshold < 15%)", rate * 100.0);
    assert!(
        rate < 0.15,
        "Split rate too high ({:.1}%) — likely too many false positives",
        rate * 100.0
    );
}
