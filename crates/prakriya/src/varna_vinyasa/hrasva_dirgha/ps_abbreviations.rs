//! Reviewed PS-Saisanik (छ) abbreviation vowel-length inventory.
//!
//! Joined abbreviations normalize initial and medial इ/उ vowels to hrasva
//! (e.g. `बीबीसी -> बिबिसी`, `सीडीओ -> सिडिओ`, `यूनेस्को -> युनेस्को`,
//! `यूनिसेफ -> युनिसेफ`). Dotted English-letter initialisms keep single-akshara
//! long `ी` (e.g. `बि.बि.सि. -> बी.बी.सी.`, `सि.डि.ओ. -> सी.डी.ओ.`) without
//! lengthening Nepali/Sanskrit abbreviations such as `त्रि.वि.` or `वि.सं.`.

use std::sync::LazyLock;

use crate::model::prakriya::Prakriya;
use crate::model::rule::Rule;
use crate::model::rule_spec::{DiagnosticKind, RuleCategory, RuleSpec};
use crate::model::step::Step;

const DATA: &str = include_str!("../../../../../data/rule_inventories/ps_abbreviations.tsv");

pub const RULE_CODE: &str = "3(क)-PS-Saisanik-(छ)";
pub const JOINED_EXPLANATION: &str =
    "शैक्षणिक व्याकरण (छ): सङ्क्षिप्त शब्दलाई थोप्लो नदिई एउटै डिकोमा लेख्दा आदि र मध्य इकार/उकार ह्रस्व हुन्छन्";
pub const DOTTED_EXPLANATION: &str =
    "शैक्षणिक व्याकरण (छ): सङ्क्षिप्त शब्द थोप्लो दिएर लेख्दा एकाक्षरी इकार दीर्घ हुन्छ";

pub const SPEC_PS_ABBREVIATION_HRASVA: RuleSpec = RuleSpec {
    id: "hd-ps-abbreviations",
    category: RuleCategory::HrasvaDirgha,
    kind: DiagnosticKind::Error,
    priority: 194,
    citation: Rule::VarnaVinyasNiyam(RULE_CODE),
    examples: &[
        ("बीबीसी", "बिबिसी"),
        ("सीडीओ", "सिडिओ"),
        ("यूनेस्को", "युनेस्को"),
        ("यूनिसेफ", "युनिसेफ"),
    ],
};

#[derive(Debug, Clone)]
struct AbbreviationEntry {
    joined: &'static str,
    joined_folded: String,
    dotted: Option<&'static str>,
    dotted_folded: Option<String>,
}

static ENTRIES: LazyLock<Vec<AbbreviationEntry>> = LazyLock::new(|| parse_inventory(DATA));

#[inline]
fn fold_vowel_char(ch: char) -> char {
    match ch {
        'ी' => 'ि',
        'ू' => 'ु',
        'ई' => 'इ',
        'ऊ' => 'उ',
        other => other,
    }
}

#[inline]
fn eq_folded(word: &str, folded: &str) -> bool {
    word.len() == folded.len() && word.chars().map(fold_vowel_char).eq(folded.chars())
}

fn fold_vowel_length(word: &str) -> String {
    word.chars().map(fold_vowel_char).collect()
}

fn parse_inventory(data: &'static str) -> Vec<AbbreviationEntry> {
    let mut entries: Vec<AbbreviationEntry> = Vec::new();
    for (line_number, [joined, dotted, _source, _status]) in
        varnavinyas_types::parse_reviewed_tsv_rows::<4>(
            data,
            "joined\tdotted\tsource\treview_status",
        )
    {
        assert!(
            !joined.is_empty(),
            "empty joined form on line {line_number}"
        );
        assert!(
            !joined.contains('.'),
            "joined abbreviation must not contain dots on line {line_number}: {joined}"
        );
        let joined_folded = fold_vowel_length(joined);
        assert!(
            !entries.iter().any(|e| e.joined_folded == joined_folded),
            "duplicate joined abbreviation on line {line_number}: {joined}"
        );

        let (dotted_opt, dotted_folded) = if dotted.is_empty() {
            (None, None)
        } else {
            assert!(
                dotted.contains('.'),
                "dotted abbreviation must contain dots on line {line_number}: {dotted}"
            );
            let folded = fold_vowel_length(dotted);
            assert!(
                !entries
                    .iter()
                    .any(|e| e.dotted_folded.as_deref() == Some(folded.as_str())),
                "duplicate dotted abbreviation on line {line_number}: {dotted}"
            );
            (Some(dotted), Some(folded))
        };

        entries.push(AbbreviationEntry {
            joined,
            joined_folded,
            dotted: dotted_opt,
            dotted_folded,
        });
    }
    entries
}

pub fn is_reviewed_joined(word: &str) -> bool {
    ENTRIES.iter().any(|entry| entry.joined == word)
}

pub fn is_joined_variant(word: &str) -> bool {
    ENTRIES
        .iter()
        .any(|entry| eq_folded(word, &entry.joined_folded))
}

pub fn rule_ps_abbreviation_hrasva(input: &str) -> Option<Prakriya> {
    let entry = ENTRIES
        .iter()
        .find(|entry| eq_folded(input, &entry.joined_folded))?;
    if input == entry.joined {
        return None;
    }

    Some(Prakriya::corrected(
        input,
        entry.joined,
        vec![Step::new(
            Rule::VarnaVinyasNiyam(RULE_CODE),
            JOINED_EXPLANATION,
            input,
            entry.joined,
        )],
    ))
}

/// Normalize a reviewed compact dotted abbreviation's vowel length under PS-Saisanik (छ).
///
/// Returns `Some(canonical)` only when `abbr` matches a reviewed dotted entry with
/// differing vowel length (e.g. `बि.बि.सि. -> बी.बी.सी.`, `सि.डि.ओ. -> सी.डी.ओ.`).
/// Returns `None` for already canonical dotted forms and for unreviewed abbreviations
/// (such as Nepali/Sanskrit `त्रि.वि.` or `वि.सं.`).
pub fn normalize_dotted_abbreviation(abbr: &str) -> Option<&'static str> {
    if !abbr.as_bytes().contains(&b'.') {
        return None;
    }
    let entry = ENTRIES.iter().find(|entry| {
        entry
            .dotted_folded
            .as_deref()
            .is_some_and(|folded| eq_folded(abbr, folded))
    })?;
    let canonical = entry.dotted?;
    if abbr == canonical {
        None
    } else {
        Some(canonical)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inventory_parses_all_source_entries() {
        assert_eq!(parse_inventory(DATA).len(), 5);
        assert!(is_reviewed_joined("बिबिसी"));
        assert!(is_reviewed_joined("युनिसेफ"));
    }

    #[test]
    fn joined_variants_normalize_and_canonical_forms_stay_clean() {
        for (wrong, expected) in [
            ("बीबीसी", "बिबिसी"),
            ("बीबिसी", "बिबिसी"),
            ("बिबीसी", "बिबिसी"),
            ("बिबिसि", "बिबिसी"),
            ("सीडीओ", "सिडिओ"),
            ("सीडिओ", "सिडिओ"),
            ("सिडीओ", "सिडिओ"),
            ("यूनेस्को", "युनेस्को"),
            ("यूनिसेफ", "युनिसेफ"),
            ("युनीसेफ", "युनिसेफ"),
            ("यूनीसेफ", "युनिसेफ"),
            ("पीएचडी", "पिएचडी"),
        ] {
            let p = rule_ps_abbreviation_hrasva(wrong).expect("expected correction");
            assert_eq!(p.output, expected, "{wrong}");
            assert_eq!(p.steps[0].rule.code(), RULE_CODE, "{wrong}");
        }

        for canonical in ["बिबिसी", "सिडिओ", "युनेस्को", "युनिसेफ", "पिएचडी"]
        {
            assert!(
                rule_ps_abbreviation_hrasva(canonical).is_none(),
                "{canonical}"
            );
        }
    }

    #[test]
    fn dotted_variants_normalize_only_reviewed_entries() {
        assert_eq!(
            normalize_dotted_abbreviation("बि.बि.सि."),
            Some("बी.बी.सी.")
        );
        assert_eq!(
            normalize_dotted_abbreviation("बि.बि.सी."),
            Some("बी.बी.सी.")
        );
        assert_eq!(normalize_dotted_abbreviation("सि.डि.ओ."), Some("सी.डी.ओ."));
        assert_eq!(
            normalize_dotted_abbreviation("पि.एच.डि."),
            Some("पी.एच.डी.")
        );

        for unchanged in [
            "बी.बी.सी.",
            "सी.डी.ओ.",
            "पी.एच.डी.",
            "त्रि.वि.",
            "वि.सं.",
            "प्रा.लि.",
            "एस.एल.सी.",
        ] {
            assert_eq!(
                normalize_dotted_abbreviation(unchanged),
                None,
                "{unchanged}"
            );
        }
    }

    #[test]
    #[should_panic(expected = "unreviewed")]
    fn unreviewed_row_is_rejected() {
        parse_inventory("joined\tdotted\tsource\treview_status\nबिबिसी\tबी.बी.सी.\tPS\tdraft");
    }

    #[test]
    #[should_panic(expected = "duplicate joined")]
    fn duplicate_joined_is_rejected() {
        parse_inventory(
            "joined\tdotted\tsource\treview_status\nबिबिसी\tबी.बी.सी.\tPS\treviewed\nबीबीसी\t\tPS\treviewed",
        );
    }
}
