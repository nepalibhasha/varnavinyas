//! Source-reviewed word formations; lexical coincidence cannot supply vigraha.
use std::sync::LazyLock;

use crate::SamasaType;

const DATA: &str = include_str!("../../../data/rule_inventories/samasa.tsv");
static ENTRIES: LazyLock<Vec<Entry<'static>>> = LazyLock::new(|| parse_inventory(DATA));

pub(super) struct Entry<'a> {
    pub word: &'a str,
    pub left: &'a str,
    pub right: &'a str,
    pub samasa_type: SamasaType,
    pub vigraha: &'a str,
}

pub(super) fn lookup(word: &str) -> Option<&'static Entry<'static>> {
    ENTRIES.iter().find(|entry| entry.word == word)
}

fn parse_inventory(data: &str) -> Vec<Entry<'_>> {
    let mut entries: Vec<Entry<'_>> = Vec::new();
    for (line_number, [word, left, right, samasa_code, vigraha, _source, _status]) in
        varnavinyas_types::parse_reviewed_tsv_rows::<7>(
            data,
            "word\tleft\tright\tsamasa_type\tvigraha\tsource\treview_status",
        )
    {
        assert!(
            [word, left, right, samasa_code, vigraha]
                .iter()
                .all(|field| !field.trim().is_empty()),
            "missing formation or provenance on line {line_number}"
        );
        assert!(
            word != left && word != right,
            "self-repeating compound on line {line_number}: {word}"
        );
        assert!(
            !entries.iter().any(|entry| entry.word == word),
            "duplicate compound on line {line_number}: {word}"
        );
        let samasa_type = match samasa_code {
            "Tatpurusha" => SamasaType::Tatpurusha,
            "Karmadharaya" => SamasaType::Karmadharaya,
            "Dvigu" => SamasaType::Dvigu,
            "Bahuvrihi" => SamasaType::Bahuvrihi,
            "Dvandva" => SamasaType::Dvandva,
            "Avyayibhava" => SamasaType::Avyayibhava,
            _ => panic!("unsupported reviewed samasa type on line {line_number}: {samasa_code}"),
        };
        entries.push(Entry {
            word,
            left,
            right,
            samasa_type,
            vigraha,
        });
    }
    entries
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER: &str = "word\tleft\tright\tsamasa_type\tvigraha\tsource\treview_status\n";

    #[test]
    fn reviewed_inventory_has_lexical_members_and_exact_compositions() {
        let lex = varnavinyas_kosha::kosha();
        for entry in parse_inventory(DATA) {
            assert!(lex.lookup(entry.left).is_some(), "{}", entry.left);
            assert!(lex.lookup(entry.right).is_some(), "{}", entry.right);
            assert!(
                format!("{}{}", entry.left, entry.right) == entry.word
                    || varnavinyas_sandhi::apply_all(entry.left, entry.right)
                        .iter()
                        .any(|result| result.output == entry.word),
                "{}: inventory pair must reproduce the word",
                entry.word
            );
        }
    }

    #[test]
    #[should_panic(expected = "missing provenance")]
    fn missing_source_is_rejected() {
        parse_inventory(&format!(
            "{HEADER}एकचक्र\tएक\tचक्र\tDvigu\tएक चक्र\t\treviewed"
        ));
    }

    #[test]
    #[should_panic(expected = "unreviewed")]
    fn unreviewed_row_is_rejected() {
        parse_inventory(&format!(
            "{HEADER}एकचक्र\tएक\tचक्र\tDvigu\tएक चक्र\tPragya\tdraft"
        ));
    }

    #[test]
    #[should_panic(expected = "duplicate compound")]
    fn duplicate_row_is_rejected() {
        let row = "एकचक्र\tएक\tचक्र\tDvigu\tएक चक्र\tPragya\treviewed\n";
        parse_inventory(&format!("{HEADER}{row}{row}"));
    }

    #[test]
    #[should_panic(expected = "self-repeating compound")]
    fn self_repeating_row_is_rejected() {
        parse_inventory(&format!(
            "{HEADER}आयात\tआ\tआयात\tTatpurusha\tआ को आयात\tPragya\treviewed"
        ));
    }
}
