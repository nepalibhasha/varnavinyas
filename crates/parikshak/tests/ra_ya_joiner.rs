//! `र्‍य` (ZWJ) in native words, `र्य` (रेफ) in Sanskrit words.

use varnavinyas_kosha::{OriginTag, kosha};
use varnavinyas_parikshak::{
    CheckOptions, Diagnostic, DiagnosticCategory, OrthographyMode, check_text,
    check_text_with_options, check_word,
};
use varnavinyas_prakriya::DiagnosticKind;

const ZWJ: &str = "\u{200d}";
const RULE_CODE: &str = "ra-ya-ZWJ";

fn with_zwj(word: &str) -> String {
    word.replace("र्य", "र्\u{200d}य")
}

fn assert_suggests(wrong: &str, right: &str) {
    for mode in [
        OrthographyMode::AcademyStrict,
        OrthographyMode::CommonEditorial,
    ] {
        let options = CheckOptions {
            orthography_mode: mode,
            ..CheckOptions::default()
        };
        let text = format!("आज {wrong} छ।");
        let found: Vec<Diagnostic> = check_text_with_options(&text, options)
            .into_iter()
            .filter(|d| d.rule.code() == RULE_CODE)
            .collect();
        assert_eq!(found.len(), 1, "{wrong:?}: {found:?}");
        assert_eq!(found[0].incorrect, wrong);
        assert_eq!(found[0].correction, right);
        assert_eq!(&text[found[0].span.0..found[0].span.1], wrong);
        assert_eq!(found[0].kind, DiagnosticKind::Variant);
        assert_eq!(found[0].category, DiagnosticCategory::Halanta);
        assert!(found[0].explanation.contains("ZWJ"));
    }
    assert_eq!(check_word(wrong).unwrap().correction, right);
    assert!(check_word(right).is_none(), "{right:?}");
    assert!(check_text(right).is_empty(), "{right:?}");
}

#[test]
fn native_words_suggest_zwj() {
    for word in [
        // Dictionary words, alone and inflected; कर्याङ is a reviewed addition.
        "र्याल",
        "र्यालको",
        "कर्याङ",
        "कर्याङमा",
        "भर्याङ",
        "भर्याङबाट",
        // Past forms of verbs in -र्नु, alone and after an infinitive.
        "गर्यो",
        "पर्यो",
        "मर्यौ",
        "पर्यौँ",
        "जानुपर्यो",
        "हुनुपर्यो",
        // Verbs in -र्याउनु.
        "पुर्याउनु",
        "पुर्याउने",
        "पुर्याएको",
        "पुर्यायो",
        "नपुर्याएको",
        "पुर्याउनुपर्यो",
    ] {
        assert_suggests(word, &with_zwj(word));
    }
    // ZWNJ is the wrong joiner here.
    assert_suggests("भर्\u{200c}याङ", "भर्\u{200d}याङ");
}

#[test]
fn sanskrit_words_keep_the_reph() {
    for word in ["सूर्य", "कार्य", "आचार्य", "कार्यालय", "सूर्यको", "आचार्यले"]
    {
        assert!(check_text(word).is_empty(), "{word}");
        assert_suggests(&with_zwj(word), word);
    }
}

#[test]
fn words_without_evidence_are_left_alone() {
    for word in [
        // The र is part of a cluster.
        "ट्र्याक",
        "चुर्\u{200d}र्याउनु",
        // Not marked as either kind.
        "अर्याल",
        "अर्\u{200d}याल",
        // Sanskrit words that resemble verb forms.
        "पर्याय",
        "मर्यादा",
        "पर्याप्त",
    ] {
        let found = check_text(word);
        assert!(
            found.iter().all(|d| d.rule.code() != RULE_CODE),
            "{word:?}: {found:?}"
        );
    }
}

#[test]
fn every_dictionary_spelling_is_consistent_with_its_evidence() {
    let (mut native, mut sanskrit) = (0, 0);
    for word in include_str!("../../../data/headwords.tsv")
        .lines()
        .filter_map(|line| line.split('\t').next())
        .filter(|word| !word.contains([' ', '/', '-']))
    {
        let flagged = |w: &str| check_word(w).is_some_and(|d| d.rule.code() == RULE_CODE);
        if word.contains("र्\u{200d}य") {
            native += 1;
            assert!(!flagged(word), "listed with ZWJ but flagged: {word:?}");
        } else if word.contains("र्य")
            && !word.contains("्र्य")
            && kosha().origin_of(word) == Some(OriginTag::Tatsam)
            && kosha().shaped_headword(word).is_none()
        {
            sanskrit += 1;
            assert!(!flagged(word), "Sanskrit word flagged: {word}");
        }
    }
    assert!(native > 500 && sanskrit > 500, "{native} / {sanskrit}");
}

#[test]
fn other_corrections_keep_the_supported_spelling() {
    // This rewrite used to drop the ZWJ from the verb.
    let found = check_text("गर्नूपर्\u{200d}यो");
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].correction, "गर्नुपर्\u{200d}यो");
    assert!(found[0].correction.contains(ZWJ));
}
