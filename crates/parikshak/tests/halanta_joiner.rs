//! ZWNJ between a halanta word and an attached विभक्ति or `हरू`.

use varnavinyas_kosha::kosha;
use varnavinyas_parikshak::{
    CheckOptions, DiagnosticCategory, OrthographyMode, check_text, check_text_with_options,
    check_word,
};
use varnavinyas_prakriya::DiagnosticKind;

const JOINED: &[(&str, &str)] = &[
    ("संसद्", "मा"),
    ("संसद्", "को"),
    ("श्रीमान्", "को"),
    ("श्रीमान्", "लाई"),
    ("परिषद्", "को"),
    ("परिषद्", "द्वारा"),
    ("भगवान्", "ले"),
    ("जगत्", "मा"),
    ("जगत्", "देखि"),
    ("विद्युत्", "बाट"),
    ("विद्वान्", "हरू"),
    ("विद्वान्", "हरूको"),
];

#[test]
fn fused_and_zwj_forms_suggest_zwnj() {
    for mode in [
        OrthographyMode::AcademyStrict,
        OrthographyMode::CommonEditorial,
    ] {
        let options = CheckOptions {
            orthography_mode: mode,
            ..CheckOptions::default()
        };
        for (main, ending) in JOINED {
            let valid = format!("{main}\u{200c}{ending}");
            for separator in ["", "\u{200d}", "\u{200c}\u{200c}"] {
                let invalid = format!("{main}{separator}{ending}");
                let text = format!("आज {invalid} छ।");
                let found = check_text_with_options(&text, options);
                assert_eq!(found.len(), 1, "{invalid:?}: {found:?}");
                assert_eq!(found[0].incorrect, invalid);
                assert_eq!(found[0].correction, valid);
                assert_eq!(&text[found[0].span.0..found[0].span.1], invalid);
                assert_eq!(found[0].kind, DiagnosticKind::Variant);
                assert_eq!(found[0].category, DiagnosticCategory::Halanta);
                assert!(found[0].explanation.contains("ZWNJ"));
                assert_eq!(check_word(&invalid).unwrap().correction, valid);
            }
            // Applying the suggestion is final.
            assert!(check_word(&valid).is_none(), "{valid:?}");
            assert!(check_text(&valid).is_empty(), "{valid:?}");
        }
    }
}

#[test]
fn unrelated_words_are_not_flagged() {
    for word in [
        // No ending, or no halanta.
        "संसद्",
        "श्रीमान्",
        "अर्थात्",
        "घरमा",
        "देशको",
        // The conjunct belongs to the word.
        "आत्मा",
        "पद्मा",
        "तक्मा",
        "छक्का",
        "हल्का",
        "हल्को",
        "सन्की",
        "धर्का",
        "फट्का",
        "पट्का",
        // Compounds and verb forms are out of scope.
        "आपत्काल",
        "पढ्नु",
        "गर्छन्",
    ] {
        let found = check_text(word);
        assert!(
            found.iter().all(|d| !d.correction.contains('\u{200c}')),
            "{word}: {found:?}"
        );
    }
}

#[test]
fn other_corrections_use_the_joiner() {
    for (wrong, expected) in [
        ("संसद् मा", "संसद्\u{200c}मा"),
        ("श्रीमानको", "श्रीमान्\u{200c}को"),
    ] {
        let found = check_text(wrong);
        assert_eq!(found.len(), 1, "{wrong}: {found:?}");
        assert_eq!(found[0].correction, expected);
        assert!(check_text(expected).is_empty(), "{expected:?}");
    }
}

#[test]
fn dictionary_headwords_are_never_flagged() {
    // Any headword that merely looks like halanta word + ending must stay clean.
    let mut checked = 0;
    for ending in [
        "हरू",
        "द्वारा",
        "देखि",
        "लाई",
        "बाट",
        "ले",
        "को",
        "का",
        "की",
        "मा",
    ] {
        let fused = format!("्{ending}");
        for word in include_str!("../../../data/headwords.tsv")
            .lines()
            .filter_map(|line| line.split('\t').next())
            .filter(|word| word.ends_with(&fused) && kosha().lookup(word).is_some())
        {
            checked += 1;
            if let Some(d) = check_word(word) {
                assert!(!d.explanation.contains("ZWNJ"), "{word}: {d:?}");
            }
        }
    }
    assert!(checked > 30, "audit covered only {checked} headwords");
}

#[test]
fn lookup_treats_both_spellings_as_one_word() {
    assert_eq!(kosha().contains("जगत्\u{200c}मा"), kosha().contains("जगत्मा"));
}

#[test]
fn joiner_does_not_hide_style_suggestions() {
    let options = CheckOptions {
        grammar: true,
        ..CheckOptions::default()
    };
    for text in ["श्रीमान्को लागि", "श्रीमान्\u{200c}को लागि"]
    {
        let found = check_text_with_options(text, options);
        assert!(
            found
                .iter()
                .any(|d| d.incorrect == text && d.correction == "श्रीमान्\u{200c}का लागि"),
            "{text:?}: {found:?}"
        );
    }
    // Informational grammar notes must not hide the joiner either.
    let found = check_text_with_options("श्रीमान्को", options);
    assert!(
        found.iter().any(|d| d.correction == "श्रीमान्\u{200c}को"),
        "{found:?}"
    );
}

#[test]
fn joined_words_get_the_same_spacing_checks_as_fused_words() {
    for (joined, expected) in [
        ("विद्वान्\u{200c}हरू ले भने।", "विद्वान्\u{200c}हरूले"),
        ("विद्वान्\u{200c}हरू लाई दिए।", "विद्वान्\u{200c}हरूलाई"),
        ("विद्वान्\u{200c}हरू बाट आयो।", "विद्वान्\u{200c}हरूबाट"),
        ("संसद्\u{200c}कोभन्दा", "संसद्\u{200c}को भन्दा"),
    ] {
        for text in [joined.to_string(), joined.replace('\u{200c}', "")] {
            let found = check_text(&text);
            assert_eq!(found.len(), 1, "{text:?}: {found:?}");
            assert_eq!(found[0].correction, expected, "{text:?}");
            assert_eq!(found[0].kind, DiagnosticKind::Error, "{text:?}");
            assert_eq!(&text[found[0].span.0..found[0].span.1], found[0].incorrect);
        }
    }
    // Ordinary र्‍ spellings now reach the same checks and must stay clean.
    for text in ["उसले काम गर्\u{200d}यो।", "घर पुर्\u{200d}याउने काम।"]
    {
        assert!(
            check_text(text).is_empty(),
            "{text:?}: {:?}",
            check_text(text)
        );
    }
}
