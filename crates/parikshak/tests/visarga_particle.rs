//! Issue #12: a missing विसर्ग and a joined particle can look the same.

use varnavinyas_parikshak::{Diagnostic, check_text};
use varnavinyas_prakriya::DiagnosticKind;

fn diagnostics_for(text: &str, token: &str) -> Vec<Diagnostic> {
    check_text(text)
        .into_iter()
        .filter(|d| d.incorrect == token)
        .collect()
}

fn assert_both_readings(text: &str, token: &str, whole_word: &str, split: &str) {
    let diagnostics = diagnostics_for(text, token);
    assert_eq!(diagnostics.len(), 1, "{text}: {diagnostics:?}");
    let diagnostic = &diagnostics[0];
    assert_eq!(diagnostic.kind, DiagnosticKind::Ambiguous, "{text}");
    assert_eq!(diagnostic.correction, whole_word, "{text}");
    let start = text.find(token).unwrap();
    assert_eq!(diagnostic.span, (start, start + token.len()), "{text}");
    let alternates: Vec<_> = diagnostic
        .alternate_reasons
        .iter()
        .filter_map(|reason| reason.correction.as_deref())
        .collect();
    assert_eq!(alternates, [split], "{text}");
}

#[test]
fn missing_visarga_and_particle_split_are_both_offered() {
    for (token, whole_word, split) in [
        ("मूलत", "मूलतः", "मूल त"),
        ("अन्तत", "अन्ततः", "अन्त त"),
        ("नामत", "नामतः", "नाम त"),
        ("मुख्यत", "मुख्यतः", "मुख्य त"),
        ("फलत", "फलतः", "फल त"),
        ("सम्भवत", "सम्भवतः", "सम्भव त"),
        ("शनै", "शनैः", "श नै"),
        // The word pass alone would guess नियत and सिद्धान्त here.
        ("नियमत", "नियमतः", "नियम त"),
        ("सिद्धान्तत", "सिद्धान्ततः", "सिद्धान्त त"),
    ] {
        assert_both_readings(token, token, whole_word, split);
    }
}

#[test]
fn neither_sentence_reading_is_forced() {
    for (text, token, whole_word, split) in [
        ("यो मूलत आर्थिक समस्या हो।", "मूलत", "मूलतः", "मूल त"),
        ("यस शब्दको मूलत संस्कृत हो।", "मूलत", "मूलतः", "मूल त"),
        ("उनी नामत मात्र अध्यक्ष हुन्।", "नामत", "नामतः", "नाम त"),
        ("मेरो नामत तिमीलाई थाहा छ।", "नामत", "नामतः", "नाम त"),
    ] {
        assert_both_readings(text, token, whole_word, split);
    }
}

#[test]
fn clear_particle_splits_stay_errors() {
    for (token, split) in [
        ("रामत", "राम त"),
        ("किताबत", "किताब त"),
        ("त्योत", "त्यो त"),
        ("जाऊत", "जाऊ त"),
    ] {
        let diagnostics = diagnostics_for(token, token);
        assert_eq!(diagnostics.len(), 1, "{token}: {diagnostics:?}");
        assert_eq!(diagnostics[0].kind, DiagnosticKind::Error, "{token}");
        assert_eq!(diagnostics[0].correction, split, "{token}");
    }
}

#[test]
fn written_out_readings_are_accepted() {
    for text in ["मूलतः", "मूल त", "नामतः", "नाम त", "अन्ततः"]
    {
        let diagnostics = check_text(text);
        assert!(diagnostics.is_empty(), "{text}: {diagnostics:?}");
    }
}
