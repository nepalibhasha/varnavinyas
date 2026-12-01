//! Lightweight, schema-checked TSV helpers for compile-time rule inventories.
//!
//! Each inventory owns its own domain struct and domain invariants; these
//! helpers centralize header matching, fixed-column splitting, blank-line
//! skipping, and provenance (`source`, `review_status`) checks.

/// Parse a tab-separated inventory with an exact header and fixed column count.
///
/// Returns `(line_number, [&str; N])` where `line_number` is 1-based.
/// Panics if the header does not match or any non-empty row does not have
/// exactly `N` tab-separated fields.
pub fn parse_tsv_rows<'a, const N: usize>(
    data: &'a str,
    expected_header: &str,
) -> Vec<(usize, [&'a str; N])> {
    let mut lines = data.lines();
    let header = lines.next();
    assert_eq!(
        header,
        Some(expected_header),
        "unexpected TSV header (expected `{expected_header}`)"
    );

    let mut rows = Vec::new();
    for (idx, line) in lines.enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let line_number = idx + 2;
        let fields: Vec<&'a str> = line.split('\t').collect();
        assert_eq!(
            fields.len(),
            N,
            "TSV line {line_number} must have {N} fields: {line}"
        );
        let array = <[&'a str; N]>::try_from(fields).expect("checked field count");
        rows.push((line_number, array));
    }
    rows
}

/// Parse a reviewed TSV inventory whose final two columns are `source`
/// (non-empty) and `review_status` (`"reviewed"`).
///
/// Panics if the header does not match, a row has the wrong column count,
/// `source` is empty/whitespace, or `review_status` is not `"reviewed"`.
pub fn parse_reviewed_tsv_rows<'a, const N: usize>(
    data: &'a str,
    expected_header: &str,
) -> Vec<(usize, [&'a str; N])> {
    assert!(
        N >= 2,
        "reviewed TSV inventory must include at least source and review_status columns"
    );
    let rows = parse_tsv_rows::<N>(data, expected_header);
    for (line_number, fields) in &rows {
        let source = fields[N - 2];
        let review_status = fields[N - 1];
        assert!(
            !source.trim().is_empty(),
            "missing provenance on TSV line {line_number}"
        );
        assert_eq!(
            review_status, "reviewed",
            "unreviewed row on TSV line {line_number} (status `{review_status}`)"
        );
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_reviewed_rows_and_skips_blank_lines() {
        let data = "word\tsource\treview_status\nप्रभु\tPS-(छ)\treviewed\n\nसाधु\tPS-(छ)\treviewed\n";
        let rows = parse_reviewed_tsv_rows::<3>(data, "word\tsource\treview_status");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0], (2, ["प्रभु", "PS-(छ)", "reviewed"]));
        assert_eq!(rows[1], (4, ["साधु", "PS-(छ)", "reviewed"]));
    }

    #[test]
    #[should_panic(expected = "unexpected TSV header")]
    fn rejects_wrong_header() {
        parse_tsv_rows::<2>("a\tb\n1\t2\n", "x\ty");
    }

    #[test]
    #[should_panic(expected = "must have 3 fields")]
    fn rejects_wrong_column_count() {
        parse_tsv_rows::<3>("a\tb\tc\n1\t2\n", "a\tb\tc");
    }

    #[test]
    #[should_panic(expected = "missing provenance")]
    fn rejects_missing_source() {
        parse_reviewed_tsv_rows::<3>(
            "word\tsource\treview_status\nप्रभु\t\treviewed\n",
            "word\tsource\treview_status",
        );
    }

    #[test]
    #[should_panic(expected = "unreviewed row")]
    fn rejects_unreviewed_status() {
        parse_reviewed_tsv_rows::<3>(
            "word\tsource\treview_status\nप्रभु\tPS-(छ)\tdraft\n",
            "word\tsource\treview_status",
        );
    }
}
