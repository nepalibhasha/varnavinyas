//! Optional ZWNJ suggestion between a halanta word and `हरू`/विभक्ति.

use varnavinyas_kosha::kosha;
use varnavinyas_parikshak::{
    CheckOptions, Diagnostic, DiagnosticCategory, check_text_with_options, check_word,
    check_word_with_options,
};
use varnavinyas_prakriya::{DiagnosticKind, Rule};

const RULE: Rule = Rule::Vyakaran("typography-halanta-zwnj");
const STYLE: CheckOptions = CheckOptions {
    grammar: true,
    orthography_mode: varnavinyas_parikshak::OrthographyMode::AcademyStrict,
    punctuation_mode: varnavinyas_parikshak::PunctuationMode::Strict,
    include_noop_heuristics: false,
};

fn suggestions(text: &str, options: CheckOptions) -> Vec<Diagnostic> {
    check_text_with_options(text, options)
        .into_iter()
        .filter(|d| d.rule == RULE)
        .collect()
}

#[test]
fn suggestion_is_optional_and_only_in_the_style_pass() {
    for (stem, ending) in [
        ("संसद्", "मा"),
        ("संसद्", "को"),
        ("श्रीमान्", "लाई"),
        ("परिषद्", "द्वारा"),
        ("भगवान्", "ले"),
        ("जगत्", "देखि"),
        ("विद्युत्", "बाट"),
        ("अहम्", "को"),
        ("विद्वान्", "हरू"),
        ("विद्वान्", "हरूको"),
    ] {
        let fused = format!("{stem}{ending}");
        let joined = format!("{stem}\u{200c}{ending}");
        let text = format!("आज {fused} छ।");

        // Default checks accept the plain spelling, even word by word.
        let default = check_text_with_options(&text, CheckOptions::default());
        assert!(default.is_empty(), "{fused}: {default:?}");
        assert!(check_word(&fused).is_none(), "{fused}");
        assert!(check_word_with_options(&fused, STYLE).is_none(), "{fused}");

        let found = suggestions(&text, STYLE);
        assert_eq!(found.len(), 1, "{fused}: {found:?}");
        assert_eq!(found[0].correction, joined);
        assert_eq!(&text[found[0].span.0..found[0].span.1], fused);
        assert_eq!(found[0].kind, DiagnosticKind::Variant);
        assert_eq!(found[0].category, DiagnosticCategory::Halanta);

        // Accepting it is final, and a typed ZWJ is the writer's choice.
        assert!(suggestions(&joined, STYLE).is_empty(), "{joined:?}");
        let zwj = format!("{stem}\u{200d}{ending}");
        assert!(suggestions(&zwj, STYLE).is_empty(), "{zwj:?}");
    }
}

#[test]
fn other_corrections_never_add_a_joiner() {
    for options in [CheckOptions::default(), STYLE] {
        for (wrong, right) in [
            ("संसद् मा", "संसद्मा"),
            ("संसद्\u{200d} मा", "संसद्\u{200d}मा"),
            ("संसद्\u{200c} मा", "संसद्\u{200c}मा"),
            ("श्रीमानको", "श्रीमान्को"),
            ("विद्वान्हरू ले", "विद्वान्हरूले"),
        ] {
            let found = check_text_with_options(wrong, options);
            assert_eq!(found.len(), 1, "{wrong:?}: {found:?}");
            assert_eq!(found[0].correction, right);
            assert_eq!(found[0].kind, DiagnosticKind::Error);
        }
    }
}

#[test]
fn phrase_suggestions_and_grammar_notes_are_kept() {
    let found = check_text_with_options("श्रीमान्को लागि", STYLE);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].correction, "श्रीमान्का लागि");

    // Every other style-mode finding is the same with or without the joiner.
    for (stem, ending) in [("संसद्", "मा"), ("विद्वान्", "हरूको"), ("भगवान्", "ले")]
    {
        let notes = |text: &str| {
            let options = CheckOptions {
                include_noop_heuristics: true,
                ..STYLE
            };
            check_text_with_options(text, options)
                .into_iter()
                .filter(|d| d.rule != RULE)
                .map(|d| d.rule)
                .collect::<Vec<_>>()
        };
        let fused = format!("{stem}{ending}");
        let joined = format!("{stem}\u{200c}{ending}");
        assert_eq!(notes(&fused), notes(&joined), "{fused}");
    }
}

#[test]
fn unsuitable_words_are_left_alone() {
    let long = format!("{}संसद्मा", "क".repeat(128));
    for word in [
        // No ending, or no halanta.
        "संसद्",
        "अर्थात्",
        "घरमा",
        // The conjunct belongs to the word.
        "आत्मा",
        "पद्मा",
        "हल्का",
        "सन्की",
        "धर्का",
        "फट्का",
        // Postpositions, not nouns.
        "बहिस्को",
        "सम्मन्मा",
        // Malformed endings.
        "संसद्हरूहरू",
        "संसद्कोको",
        "संसद्कोहरू",
        // Compounds, verbs, and tokens over the length guard.
        "आपत्काल",
        "पढ्नु",
        &long,
    ] {
        let found = suggestions(word, STYLE);
        assert!(found.is_empty(), "{word}: {found:?}");
    }
}

#[test]
fn dictionary_headwords_are_never_flagged() {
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
            assert!(suggestions(word, STYLE).is_empty(), "{word}");
        }
    }
    assert!(checked > 30, "audit covered only {checked} headwords");
}
