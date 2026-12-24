use crate::AffixKind;
use std::sync::LazyLock;

const DATA: &str = include_str!("../../../data/rule_inventories/relational_suffixes.tsv");
static FORMS: LazyLock<Vec<(&str, AffixKind)>> = LazyLock::new(|| parse(DATA));

pub(crate) fn suffix_kind(form: &str) -> Option<AffixKind> {
    FORMS
        .binary_search_by_key(&form, |&(text, _)| text)
        .ok()
        .map(|idx| FORMS[idx].1)
}

fn parse(data: &str) -> Vec<(&str, AffixKind)> {
    let mut forms = Vec::new();
    for (line_number, [form, kind_code, _source, _status]) in
        varnavinyas_types::parse_reviewed_tsv_rows::<4>(data, "form\tkind\tsource\treview_status")
    {
        assert!(
            !form.is_empty(),
            "missing relational suffix evidence on line {line_number}"
        );
        assert!(
            !forms.iter().any(|(existing, _)| *existing == form),
            "duplicate relational suffix on line {line_number}: {form}"
        );
        let kind = match kind_code {
            "postposition" => AffixKind::Postposition,
            "comparison_marker" => AffixKind::ComparisonMarker,
            _ => panic!("unsupported relational suffix kind on line {line_number}: {kind_code}"),
        };
        forms.push((form, kind));
    }
    forms.sort_unstable_by_key(|&(text, _)| text);
    forms
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inventory_classifies_only_reviewed_relational_suffixes() {
        for (form, kind) in parse(DATA) {
            assert!(crate::tables::CASE_MARKERS.contains(&form), "{form}");
            assert_eq!(suffix_kind(form), Some(kind));
        }
        for form in ["को", "की", "का", "ले", "लाई", "मा", "रहेको"]
        {
            assert_eq!(suffix_kind(form), None);
        }
    }

    #[test]
    fn inventory_rejects_missing_source_status_and_duplicates() {
        for row in [
            "सम्म\tpostposition\t\treviewed",
            "सम्म\tpostposition\tsource\tdraft",
            "सम्म\tunknown\tsource\treviewed",
            "सम्म\tpostposition\tsource\treviewed\nसम्म\tpostposition\tsource\treviewed",
        ] {
            let data = format!("form\tkind\tsource\treview_status\n{row}");
            assert!(std::panic::catch_unwind(|| parse(&data)).is_err());
        }
    }
}
