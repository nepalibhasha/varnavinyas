//! Issue #12: a consonant rule must not turn a misspelling into a different word.

use varnavinyas_parikshak::{
    CheckOptions, Diagnostic, OrthographyMode, check_text, check_text_with_options, check_word,
};
use varnavinyas_prakriya::DiagnosticKind;

fn diagnose(word: &str) -> Diagnostic {
    check_word(word).unwrap_or_else(|| panic!("{word} should be diagnosed"))
}

/// The closer word comes first, the rule's word is an alternate, and neither is
/// applied by Fix All.
fn assert_competing(word: &str, suggestion: &str, alternate: &str) {
    let diagnostic = diagnose(word);
    assert_eq!(diagnostic.kind, DiagnosticKind::Ambiguous, "{word}");
    assert_eq!(diagnostic.correction, suggestion, "{word}");
    assert!(diagnostic.confidence < 0.8, "{word}");
    assert!(
        diagnostic
            .alternate_reasons
            .iter()
            .any(|reason| reason.correction.as_deref() == Some(alternate)),
        "{word} should keep {alternate} as an alternate: {diagnostic:?}"
    );
}

#[test]
fn closer_headword_is_suggested_without_blocking() {
    for (word, suggestion, alternate) in [
        ("पछी", "पछि", "पक्षी"),
        ("पक्षि", "पक्षी", "पछि"),
        ("गनेश", "गणेश", "गनेस"),
        ("दक्षिन", "दक्षिण", "दच्छिन"),
        ("लक्ष्मन", "लक्ष्मण", "लछ्मन"),
        ("शरन", "शरण", "सरन"),
    ] {
        assert_competing(word, suggestion, alternate);
    }
}

#[test]
fn endings_stay_on_both_readings() {
    for (word, suggestion, alternate) in [
        ("पछीको", "पछिको", "पक्षीको"),
        ("पछीबाट", "पछिबाट", "पक्षीबाट"),
        ("पछीले", "पछिले", "पक्षीले"),
        ("गनेशले", "गणेशले", "गनेसले"),
        ("गनेशको", "गणेशको", "गनेसको"),
        ("गनेशहरू", "गणेशहरू", "गनेसहरू"),
    ] {
        assert_competing(word, suggestion, alternate);
    }
}

/// Mirrors the web editor's Fix All: high-confidence errors only.
fn fix_all(text: &str, options: CheckOptions) -> String {
    let mut errors = check_text_with_options(text, options);
    errors.retain(|d| d.kind == DiagnosticKind::Error && d.confidence >= 0.8);
    errors.sort_by_key(|d| std::cmp::Reverse(d.span.0));
    let mut result = text.to_string();
    for d in errors {
        result.replace_range(d.span.0..d.span.1, &d.correction);
    }
    result
}

#[test]
fn whole_word_rewrites_do_not_override_an_inflected_reading() {
    // पच्छिमा, छत्रिका and सनकी are dictionary words, so the consonant rules
    // reach them from the joined form.
    for (word, suggestion, alternates) in [
        ("पक्षिमा", "पक्षीमा", &["पछिमा", "पच्छिमा"][..]),
        ("क्षत्रिका", "क्षत्रीका", &["छत्रिका"]),
        ("शनकी", "शणकी", &["सनकी"]),
    ] {
        for alternate in alternates {
            assert_competing(word, suggestion, alternate);
        }
    }
    // The correction table still settles its own entries.
    assert_eq!(diagnose("शहिदको").correction, "सहिदको");
}

#[test]
fn fix_all_leaves_joined_and_separated_endings_alone() {
    for text in [
        "पक्षिमा रोग देखियो।",
        "पक्षि मा रोग देखियो।",
        "क्षत्रिका कुरा सुन।",
        "क्षत्रि का कुरा सुन।",
        "शनकी डोरी बलियो छ।",
        "शन की डोरी बलियो छ।",
    ] {
        for grammar in [false, true] {
            for orthography_mode in [
                OrthographyMode::AcademyStrict,
                OrthographyMode::CommonEditorial,
            ] {
                let options = CheckOptions {
                    grammar,
                    orthography_mode,
                    ..CheckOptions::default()
                };
                let fixed = fix_all(text, options);
                assert_eq!(fixed, text);
                assert_eq!(fix_all(&fixed, options), fixed);
            }
        }
    }
}

#[test]
fn reviewed_iksha_pair_does_not_extend_to_other_words() {
    for word in ["इक्षा", "इक्षाको", "इक्षाले"] {
        let diagnostic = diagnose(word);
        assert_eq!(diagnostic.kind, DiagnosticKind::Error, "{word}");
        assert_eq!(diagnostic.correction, word.replace("क्ष", "च्छ"));
    }
    // ईक्षित and इच्छित are both dictionary words.
    assert_competing("इक्षित", "ईक्षित", "इच्छित");
    assert_competing("इक्षितको", "ईक्षितको", "इच्छितको");
}

#[test]
fn sentences_have_no_error_to_apply() {
    for text in [
        "पहिले काम गर, पछी खेल।",
        "यो पछी उड्न सक्दैन।",
        "गनेशले भन्यो।",
        "दक्षिनबाट हावा आयो।",
    ] {
        let errors: Vec<_> = check_text(text)
            .into_iter()
            .filter(|d| d.kind == DiagnosticKind::Error)
            .collect();
        assert!(errors.is_empty(), "{text}: {errors:?}");
    }
}

#[test]
fn clear_corrections_from_the_same_rules_stay_errors() {
    for (word, correction) in [
        ("अछर", "अक्षर"),
        ("लछ्य", "लक्ष्य"),
        ("शडक", "सडक"),
        // ईक्षा and शहीद are headwords, but these pairs are reviewed.
        ("इक्षा", "इच्छा"),
        ("शहिद", "सहिद"),
        // महीश is a headword, but this is not a rewrite to स.
        ("महिश", "महिष"),
        // A numbered vowel rule already settles these.
        ("ईच्छा", "इच्छा"),
        ("शीर", "शिर"),
    ] {
        let diagnostic = diagnose(word);
        assert_eq!(diagnostic.kind, DiagnosticKind::Error, "{word}");
        assert_eq!(diagnostic.correction, correction, "{word}");
    }
}

#[test]
fn correct_spellings_are_accepted() {
    for word in [
        "पछि",
        "पछिबाट",
        "पक्षी",
        "पक्षीको",
        "गणेश",
        "गणेशले",
        "गनेस",
        "दक्षिण",
    ] {
        let diagnostic = check_word(word);
        assert!(diagnostic.is_none(), "{word}: {diagnostic:?}");
    }
}
