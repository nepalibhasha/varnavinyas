//! Reviewed two-word spacing prescriptions, not morphological decomposition.
use std::sync::LazyLock;

const DATA: &str = include_str!("../../../../data/rule_inventories/institutional_spacing.tsv");
const SOURCE: &str = "PS-Saisanik:5(आ)(ख)";
static PHRASES: LazyLock<Vec<Phrase<'static>>> = LazyLock::new(|| parse(DATA));

pub(super) struct Phrase<'a> {
    pub left: &'a str,
    pub right: &'a str,
}

pub(super) fn phrases() -> &'static [Phrase<'static>] {
    &PHRASES
}

fn parse(data: &str) -> Vec<Phrase<'_>> {
    let mut phrases: Vec<Phrase<'_>> = Vec::new();
    for (line_number, [left, right, source, _status]) in
        varnavinyas_types::parse_reviewed_tsv_rows::<4>(data, "left\tright\tsource\treview_status")
    {
        assert!(
            !left.is_empty() && !right.is_empty(),
            "missing field on line {line_number}"
        );
        assert!(
            [left, right]
                .iter()
                .all(|f| !f.chars().any(char::is_whitespace)),
            "spacing pair members must be single words on line {line_number}"
        );
        assert!(
            source.split(';').any(|s| s == SOURCE),
            "missing rule source on line {line_number}: {source}"
        );
        assert!(
            !phrases.iter().any(|p| p.left == left && p.right == right),
            "duplicate spacing pair on line {line_number}: {left} {right}"
        );
        phrases.push(Phrase { left, right });
    }
    phrases
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inventory_contains_source_pairs_without_generalizing_member_words() {
        assert_eq!(phrases().len(), 22);
        assert!(
            phrases()
                .iter()
                .any(|p| p.left == "समाज" && p.right == "सेवा")
        );
        assert!(!phrases().iter().any(|p| matches!(p.left, "वायु" | "जन")));
    }

    #[test]
    fn inventory_rejects_missing_source_unreviewed_and_duplicate_pairs() {
        for row in [
            "समाज\tसेवा\t\treviewed",
            "समाज\tसेवा\tOtherSource\treviewed",
            "समाज\tसेवा\tPS-Saisanik:5(आ)(ख)\tdraft",
            "समाज\tसेवा\tPS-Saisanik:5(आ)(ख)\treviewed\nसमाज\tसेवा\tPS-Saisanik:5(आ)(ख)\treviewed",
            "समाज सेवा\tसेवा\tPS-Saisanik:5(आ)(ख)\treviewed",
        ] {
            let data = format!("left\tright\tsource\treview_status\n{row}");
            assert!(std::panic::catch_unwind(|| parse(&data)).is_err());
        }
    }
}
