//! Exact source examples, not a blanket rule for every word ending in ऊ.
use std::sync::LazyLock;

const DATA: &str = include_str!("../../../../../data/rule_inventories/ps_final_u_hrasva.tsv");
static WORDS: LazyLock<Vec<&'static str>> = LazyLock::new(|| parse_inventory(DATA));
pub(super) const RULE_CODE: &str = "3(क)(इ)-PS-Saisanik-(छ)";
pub(super) const EXPLANATION: &str =
    "शैक्षणिक व्याकरण (छ): नु, भु, धु, रु, लु अन्त्य भएका सूचीकृत तत्सम शब्दमा उकार ह्रस्व हुन्छ";

pub(super) fn is_reviewed_example(word: &str) -> bool {
    WORDS.binary_search(&word).is_ok()
}

fn parse_inventory(data: &str) -> Vec<&str> {
    let mut words = Vec::new();
    for (line_number, [word, _source, _status]) in
        varnavinyas_types::parse_reviewed_tsv_rows::<3>(data, "word\tsource\treview_status")
    {
        assert!(!word.is_empty(), "missing provenance on line {line_number}");
        assert!(
            ["नु", "भु", "धु", "रु", "लु"]
                .iter()
                .any(|ending| word.ends_with(ending)),
            "not a source final-उ class on line {line_number}: {word}"
        );
        assert!(
            !words.contains(&word),
            "duplicate example on line {line_number}: {word}"
        );
        words.push(word);
    }
    words.sort_unstable();
    words
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_examples_are_unique_and_do_not_include_long_vowel_neighbors() {
        assert_eq!(parse_inventory(DATA).len(), 15);
        assert!(is_reviewed_example("प्रभु"));
        assert!(is_reviewed_example("श्रद्धालु"));
        assert!(!is_reviewed_example("वधू"));
        assert!(!is_reviewed_example("वधु"));
    }

    #[test]
    #[should_panic(expected = "missing provenance")]
    fn missing_source_is_rejected() {
        parse_inventory("word\tsource\treview_status\nप्रभु\t\treviewed");
    }

    #[test]
    #[should_panic(expected = "unreviewed")]
    fn unreviewed_row_is_rejected() {
        parse_inventory("word\tsource\treview_status\nप्रभु\tPS-Saisanik-(छ)\tdraft");
    }

    #[test]
    #[should_panic(expected = "duplicate example")]
    fn duplicate_example_is_rejected() {
        parse_inventory(
            "word\tsource\treview_status\nप्रभु\tPS-(छ)\treviewed\nप्रभु\tPS-(छ)\treviewed",
        );
    }
}
