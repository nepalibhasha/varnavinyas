//! A correction elsewhere in a word keeps the ZWNJ/ZWJ the writer typed.

use varnavinyas_parikshak::{
    CheckOptions, Diagnostic, OrthographyMode, check_text_with_options, check_word,
};
use varnavinyas_prakriya::DiagnosticKind;

const ZWNJ: char = '\u{200c}';
const ZWJ: char = '\u{200d}';

/// `J` marks where the joiner goes.
fn mark(text: &str, joiner: char) -> String {
    text.replace('J', &joiner.to_string())
}

fn all_options() -> impl Iterator<Item = CheckOptions> {
    [false, true].into_iter().flat_map(|grammar| {
        [
            OrthographyMode::AcademyStrict,
            OrthographyMode::CommonEditorial,
        ]
        .into_iter()
        .map(move |orthography_mode| CheckOptions {
            grammar,
            orthography_mode,
            ..CheckOptions::default()
        })
    })
}

/// Mirrors the web editor's Fix All: high-confidence errors only.
fn fix_all(text: &str, options: CheckOptions) -> String {
    let mut diagnostics: Vec<Diagnostic> = check_text_with_options(text, options)
        .into_iter()
        .filter(|d| d.kind == DiagnosticKind::Error && d.confidence >= 0.8)
        .collect();
    diagnostics.sort_by_key(|d| std::cmp::Reverse(d.span.0));
    let mut result = text.to_string();
    for d in diagnostics {
        result.replace_range(d.span.0..d.span.1, &d.correction);
    }
    result
}

#[test]
fn corrections_keep_joiners_in_every_mode() {
    for joiner in [ZWNJ, ZWJ] {
        for (input, expected) in [
            ("विद्वत्Jपरिषदको", "विद्वत्Jपरिषद्को"),
            // Joining a separated ending goes through a second correction path.
            ("विद्वत्Jपरिषद को", "विद्वत्Jपरिषद्को"),
            // Independent of the halanta policy: a vowel correction.
            ("गर्नूपर्Jयो", "गर्नुपर्Jयो"),
        ] {
            let (input, expected) = (mark(input, joiner), mark(expected, joiner));
            for options in all_options() {
                let diagnostics = check_text_with_options(&input, options);
                let diagnostic = diagnostics
                    .iter()
                    .find(|d| d.kind == DiagnosticKind::Error)
                    .unwrap_or_else(|| panic!("{input:?} {options:?}: {diagnostics:?}"));
                assert_eq!(diagnostic.span, (0, input.len()));
                assert_eq!(diagnostic.incorrect, input);
                assert_eq!(diagnostic.correction, expected, "{options:?}");

                let fixed = fix_all(&input, options);
                assert_eq!(fixed, expected, "{options:?}");
                assert_eq!(fix_all(&fixed, options), expected, "{options:?}");
            }
        }
    }
}

#[test]
fn joiner_code_points_are_exact() {
    for joiner in [ZWNJ, ZWJ] {
        let word = format!("विद्वत्{joiner}परिषदको");
        let correction = check_word(&word).expect("correction").correction;
        let joiners: Vec<(usize, char)> = correction
            .chars()
            .enumerate()
            .filter(|(_, ch)| matches!(*ch, ZWNJ | ZWJ))
            .collect();
        assert_eq!(joiners, [("विद्वत्".chars().count(), joiner)]);
    }
}

#[test]
fn correct_words_and_words_without_joiners_are_unchanged() {
    for options in all_options() {
        for joiner in [ZWNJ, ZWJ] {
            let word = mark("विद्वत्Jपरिषद्को", joiner);
            assert_eq!(fix_all(&word, options), word);
        }
        assert_eq!(fix_all("विद्वत्परिषदको", options), "विद्वत्परिषद्को");
    }
}

#[test]
fn a_joiner_at_a_rewritten_cluster_is_dropped() {
    for joiner in [ZWNJ, ZWJ] {
        let word = mark("झण्Jडा", joiner);
        assert_eq!(check_word(&word).expect("correction").correction, "झन्डा");
    }
}

#[test]
fn editorial_mode_accepts_a_reviewed_variant_with_a_joiner() {
    let options = CheckOptions {
        orthography_mode: OrthographyMode::CommonEditorial,
        ..CheckOptions::default()
    };
    for joiner in [ZWNJ, ZWJ] {
        let word = mark("कांग्Jरेस", joiner);
        let diagnostics = check_text_with_options(&word, options);
        assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
        assert_eq!(diagnostics[0].kind, DiagnosticKind::Variant);
        assert_eq!(diagnostics[0].correction, mark("काङ्ग्Jरेस", joiner));
    }
}
