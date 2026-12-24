//! Reviewed derivations: a mechanically removable ी is not proof of an ई suffix.
use std::sync::LazyLock;

const DATA: &str = include_str!("../../../../../data/rule_inventories/ii_suffix_derivatives.tsv");
static DERIVATIVES: LazyLock<Vec<&'static str>> = LazyLock::new(|| parse_inventory(DATA));
pub(super) const EXPLANATION: &str = "'ई' प्रत्यय अन्त्यमा आउने शब्दहरू दीर्घ हुन्छन्";

pub(super) fn is_reviewed_derivative(word: &str) -> bool {
    DERIVATIVES.binary_search(&word).is_ok()
}

fn parse_inventory(data: &str) -> Vec<&str> {
    let mut outputs = Vec::new();
    for (line_number, [root, output, _source, _status]) in
        varnavinyas_types::parse_reviewed_tsv_rows::<4>(data, "root\toutput\tsource\treview_status")
    {
        assert!(!root.is_empty(), "missing provenance on line {line_number}");
        assert_eq!(
            output,
            format!("{root}ी"),
            "invalid ई derivative on line {line_number}: {root} -> {output}"
        );
        assert!(
            !outputs.contains(&output),
            "duplicate derivative on line {line_number}: {output}"
        );
        outputs.push(output);
    }
    outputs.sort_unstable();
    outputs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_examples_are_reviewed_and_unique() {
        assert_eq!(parse_inventory(DATA).len(), 6);
        assert!(is_reviewed_derivative("योगी"));
        assert!(!is_reviewed_derivative("हामी"));
    }

    #[test]
    #[should_panic(expected = "missing provenance")]
    fn missing_source_is_rejected() {
        parse_inventory("root\toutput\tsource\treview_status\nयोग\tयोगी\t\treviewed");
    }

    #[test]
    #[should_panic(expected = "unreviewed")]
    fn unreviewed_row_is_rejected() {
        parse_inventory("root\toutput\tsource\treview_status\nयोग\tयोगी\tNotices-3(क)(ऊ)-1\tdraft");
    }
}
