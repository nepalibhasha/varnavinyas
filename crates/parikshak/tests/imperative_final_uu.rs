//! Issue #11: commands ending in ऊ are valid under PS (म) and must survive Fix All.

use varnavinyas_parikshak::{
    CheckOptions, Diagnostic, OrthographyMode, check_text, check_text_with_options, check_word,
};
use varnavinyas_prakriya::{DiagnosticKind, Rule};

fn assert_accepted(word: &str) {
    let diagnostic = check_word(word);
    assert!(
        diagnostic.is_none(),
        "{word} should be accepted: {diagnostic:?}"
    );
}

fn assert_correction(word: &str, correction: &str, kind: DiagnosticKind) -> Diagnostic {
    let diagnostic = check_word(word).unwrap_or_else(|| panic!("{word} should be diagnosed"));
    assert_eq!(diagnostic.correction, correction, "{word}");
    assert_eq!(diagnostic.kind, kind, "{word}");
    diagnostic
}

/// Apply every `Error`, as the web editor's Fix All does, until nothing changes.
fn fix_all(text: &str) -> (String, usize) {
    let mut text = text.to_string();
    for pass in 0..5 {
        let mut errors: Vec<_> = check_text(&text)
            .into_iter()
            .filter(|d| d.kind == DiagnosticKind::Error && d.incorrect != d.correction)
            .collect();
        if errors.is_empty() {
            return (text, pass);
        }
        errors.sort_by_key(|d| std::cmp::Reverse(d.span.0));
        for d in errors {
            text.replace_range(d.span.0..d.span.1, &d.correction);
        }
    }
    panic!("Fix All did not settle: {text}");
}

#[test]
fn every_school_grammar_example_is_accepted() {
    for word in ["खाऊ", "गाऊ", "जाऊ", "बसूँ", "हेरूँ", "देखाऊ", "पढ्नू", "जानू"]
    {
        assert_accepted(word);
    }
}

#[test]
fn commands_with_dictionary_infinitives_are_accepted() {
    // बजाऊ and नगाऊ also guard the nearby-word fallback, which offered बचाऊ
    // ("save") and नखाऊ ("don't eat").
    for word in [
        "आऊ",
        "पठाऊ",
        "बनाऊ",
        "पाऊ",
        "सुनाऊ",
        "बजाऊ",
        "बचाऊ",
        "लाऊ",
        "नखाऊ",
        "नदेखाऊ",
        "नगाऊ",
    ] {
        assert_accepted(word);
    }
}

#[test]
fn notice_o_commands_stay_valid() {
    for word in ["खाओ", "गाओ", "जाओ"] {
        assert_accepted(word);
    }
    assert_correction("बनाऊस्", "बनाओस्", DiagnosticKind::Error);
    assert_correction("देऊस्", "देओस्", DiagnosticKind::Error);
}

#[test]
fn short_command_suggests_the_long_form_without_blocking() {
    for (word, correction) in [
        ("खाउ", "खाऊ"),
        ("जाउ", "जाऊ"),
        ("गाउ", "गाऊ"),
        ("नखाउ", "नखाऊ"),
        ("नजाउ", "नजाऊ"),
        ("नगाउ", "नगाऊ"),
    ] {
        let diagnostic = assert_correction(word, correction, DiagnosticKind::Ambiguous);
        assert_eq!(diagnostic.rule, Rule::VarnaVinyasNiyam("3(क)(ऊ)-10"));
    }
    // A case ending rules the command out, so no गाऊको or खाऊको.
    for word in ["गाउको", "खाउको", "जाउहरू"] {
        let diagnostic = check_word(word);
        assert!(
            diagnostic
                .as_ref()
                .is_none_or(|d| !d.correction.contains('ऊ')),
            "{word}: {diagnostic:?}"
        );
    }
    // Neither source lists राऊ; राओ is a particle, not its command.
    assert_accepted("राउ");
}

#[test]
fn source_listed_nominals_are_suggested_without_blocking_the_command() {
    // केराऊ reaches this through 3(क)(इ)-2; the others through 3(क)(इ)-3.
    for (word, nominal) in [
        ("टिकाऊ", "टिकाउ"),
        ("बिकाऊ", "बिकाउ"),
        ("घेराऊ", "घेराउ"),
        ("पक्राऊ", "पक्राउ"),
        ("केराऊ", "केराउ"),
        ("भाऊ", "भाउ"),
        ("दाऊ", "दाउ"),
    ] {
        assert_correction(word, nominal, DiagnosticKind::Ambiguous);
        assert_accepted(nominal);
    }
}

#[test]
fn nouns_without_a_verb_are_still_corrected() {
    for (word, correction) in [("घाऊ", "घाउ"), ("माऊ", "माउ"), ("आलू", "आलु")]
    {
        assert_correction(word, correction, DiagnosticKind::Error);
    }
}

#[test]
fn case_and_plural_endings_rule_out_the_command() {
    for (word, correction) in [
        ("घेराऊको", "घेराउको"),
        ("केराऊमा", "केराउमा"),
        ("बिकाऊहरू", "बिकाउहरू"),
        ("पाऊको", "पाउको"),
        ("पुलाऊको", "पुलाउको"),
    ] {
        assert_correction(word, correction, DiagnosticKind::Error);
    }
    // A particle can follow a command, so it does not settle the reading.
    assert_correction("घेराऊपनि", "घेराउपनि", DiagnosticKind::Ambiguous);
}

#[test]
fn particles_after_a_command_are_never_respelled() {
    for word in [
        "नगाऊपनि",
        "जोडाऊपनि",
        "बुडाऊपनि",
        "गाऊपनि",
        "पठाऊपनि",
        "नदेखाऊपनि",
        "पिऊपनि",
        "पठाऊपनित",
        "पराऊनि",
        "पराऊनै",
    ] {
        assert_accepted(word);
    }
    // The spacing pass may still separate a particle, letters unchanged.
    for word in ["पठाऊपनि", "खाऊनि", "खाऊत", "टिकाऊपनि", "पराऊनि"]
    {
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
                for d in check_text_with_options(word, options) {
                    if d.kind != DiagnosticKind::Ambiguous {
                        assert_eq!(d.correction.replace(' ', ""), word, "{d:?}");
                    }
                }
            }
        }
    }
    // Emphatic कै marks a noun, so the command reading does not protect it.
    assert!(check_word("घेराऊकै").is_some());
}

#[test]
fn long_particle_runs_are_checked_without_backtracking() {
    // Just under the 128-character limit, with and without a known command.
    for stem in ["पठाऊ", "घाऊ"] {
        for particle in ["नै", "पो"] {
            let word = format!("{stem}{}", particle.repeat(60));
            assert!(word.chars().count() <= 128);
            let _ = check_word(&word);
            let _ = check_text(&word);
        }
    }
}

#[test]
fn fix_all_preserves_commands_and_settles_in_one_pass() {
    assert_eq!(fix_all("खाऊत"), ("खाऊ त".to_string(), 1));
    for text in [
        "तिमी भात खाऊ ।",
        "मलाई देखाऊ ।",
        "यो सरकार पाँच वर्ष टिकाऊ ।",
        "तिमी भात खाउ ।",
        "यो चिठी पठाऊपनि ।",
    ] {
        assert_eq!(fix_all(text), (text.to_string(), 0));
    }
}
