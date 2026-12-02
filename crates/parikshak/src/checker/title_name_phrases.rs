//! Reviewed title-name spacing pairs from PS-Saisanik 5(आ)(ञ) and Notices 3(घ)-पदवियोग-१२.
use std::sync::LazyLock;

const DATA: &str = include_str!("../../../../data/rule_inventories/title_name_spacing.tsv");
const ALLOWED_SOURCES: &[&str] = &["PS-Saisanik:5(आ)(ञ)", "Notices:3(घ)-पदवियोग-१२"];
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
            "title-name pair members must be single words on line {line_number}"
        );
        assert!(
            !source.is_empty() && source.split(';').all(|s| ALLOWED_SOURCES.contains(&s)),
            "unexpected rule source on line {line_number}: {source}"
        );
        assert!(
            !phrases.iter().any(|p| p.left == left && p.right == right),
            "duplicate title-name pair on line {line_number}: {left} {right}"
        );
        phrases.push(Phrase { left, right });
    }
    phrases
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inventory_contains_reviewed_title_name_pairs() {
        assert_eq!(phrases().len(), 15);
        for (left, right) in [
            ("फेवा", "ताल"),
            ("रारा", "ताल"),
            ("बुद्ध", "धर्म"),
            ("मुगु", "जिल्ला"),
            ("कोसी", "नदी"),
        ] {
            assert!(
                phrases().iter().any(|p| p.left == left && p.right == right),
                "expected reviewed title-name pair {left} {right}"
            );
        }
    }

    #[test]
    fn inventory_rejects_missing_source_unreviewed_and_duplicate_pairs() {
        for row in [
            "फेवा\tताल\t\treviewed",
            "फेवा\tताल\tOtherSource\treviewed",
            "फेवा\tताल\tPS-Saisanik:5(आ)(ञ)\tdraft",
            "फेवा\tताल\tPS-Saisanik:5(आ)(ञ)\treviewed\nफेवा\tताल\tPS-Saisanik:5(आ)(ञ)\treviewed",
            "फेवा ताल\tताल\tPS-Saisanik:5(आ)(ञ)\treviewed",
        ] {
            let data = format!("left\tright\tsource\treview_status\n{row}");
            assert!(std::panic::catch_unwind(|| parse(&data)).is_err());
        }
    }
}
