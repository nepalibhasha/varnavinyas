//! Source-reviewed semantic evidence; a final vowel or guessed POS is not enough.
use std::sync::LazyLock;

const DATA: &str =
    include_str!("../../../../../data/rule_inventories/final_ii_semantic_classes.tsv");
static ENTRIES: LazyLock<Vec<Entry<'static>>> = LazyLock::new(|| parse_inventory(DATA));

pub(super) struct Entry<'a> {
    pub word: &'a str,
    pub rule_code: &'static str,
    pub explanation: &'static str,
}

pub(super) fn lookup(word: &str) -> Option<&'static Entry<'static>> {
    ENTRIES
        .binary_search_by_key(&word, |entry| entry.word)
        .ok()
        .map(|idx| &ENTRIES[idx])
}

fn parse_inventory(data: &str) -> Vec<Entry<'_>> {
    let mut entries: Vec<Entry<'_>> = Vec::new();
    for (line_number, [word, class, source, _status]) in
        varnavinyas_types::parse_reviewed_tsv_rows::<4>(data, "word\tclass\tsource\treview_status")
    {
        assert!(!word.is_empty(), "missing provenance on line {line_number}");
        assert!(
            word.ends_with('ी'),
            "not an ई-final source example on line {line_number}: {word}"
        );
        let (source_code, rule_code, explanation) = match class {
            "feminine_adjective" => (
                "Notices-3(क)(ऊ)-4",
                "3(क)(ऊ)-4",
                "सूचीकृत स्त्रीलिङ्गी विशेषणको अन्त्यमा ईकार दीर्घ हुन्छ",
            ),
            "inanimate_noun" => (
                "Notices-3(क)(ऊ)-6",
                "3(क)(ऊ)-6",
                "सूचीकृत ईकारान्त निर्जीव नामको अन्त्यमा ईकार दीर्घ हुन्छ",
            ),
            "ps_inanimate_noun" => (
                "PS-Saisanik-ह्रस्वदीर्घ-(थ)",
                "PS-Saisanik-ह्रस्वदीर्घ-(थ)",
                "शैक्षणिक व्याकरण (थ): सूचीकृत निर्जीव वस्तुबोधक नाममा अन्त्यको ईकार दीर्घ हुन्छ",
            ),
            "ps_animate_noun" => (
                "PS-Saisanik-ह्रस्वदीर्घ-(थ)-सजीव",
                "PS-Saisanik-ह्रस्वदीर्घ-(थ)-सजीव",
                "शैक्षणिक व्याकरण (थ): सूचीकृत सजीव नामका अन्त्यमा ईकार दीर्घ हुन्छ",
            ),
            _ => panic!("unknown semantic class on line {line_number}: {class}"),
        };
        assert!(
            source.split(';').any(|code| code == source_code),
            "class/source mismatch on line {line_number}: {word}"
        );
        assert!(
            !entries.iter().any(|entry| entry.word == word),
            "duplicate example on line {line_number}: {word}"
        );
        entries.push(Entry {
            word,
            rule_code,
            explanation,
        });
    }
    entries.sort_unstable_by_key(|entry| entry.word);
    entries
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_source_examples_have_reviewed_semantic_evidence() {
        assert_eq!(parse_inventory(DATA).len(), 33);
        assert_eq!(lookup("गोरी").unwrap().rule_code, "3(क)(ऊ)-4");
        assert_eq!(lookup("फर्सी").unwrap().rule_code, "3(क)(ऊ)-6");
        assert_eq!(
            lookup("कोदाली").unwrap().rule_code,
            "PS-Saisanik-ह्रस्वदीर्घ-(थ)"
        );
        for word in ["सम्धी", "जोगी", "खसी", "हात्ती"] {
            assert_eq!(
                lookup(word).unwrap().rule_code,
                "PS-Saisanik-ह्रस्वदीर्घ-(थ)-सजीव"
            );
        }
        for word in ["माथि", "प्रभु", "ज्ञानी", "अपरिचिती"]
        {
            assert!(lookup(word).is_none(), "{word}");
        }
    }

    #[test]
    fn invalid_rows_are_rejected() {
        let header = "word\tclass\tsource\treview_status\n";
        for row in [
            "गोरी\tfeminine_adjective\t\treviewed",
            "गोरी\tfeminine_adjective\tNotices-3(क)(ऊ)-4\tdraft",
            "गोरी\tnoun\tNotices-3(क)(ऊ)-4\treviewed",
            "गोरी\tfeminine_adjective\tNotices-3(क)(ऊ)-6\treviewed",
            "गोरि\tfeminine_adjective\tNotices-3(क)(ऊ)-4\treviewed",
            "गोरी\tfeminine_adjective\tNotices-3(क)(ऊ)-4\treviewed\nगोरी\tfeminine_adjective\tNotices-3(क)(ऊ)-4\treviewed",
        ] {
            assert!(
                std::panic::catch_unwind(|| {
                    let _ = parse_inventory(&format!("{header}{row}"));
                })
                .is_err()
            );
        }
    }
}
