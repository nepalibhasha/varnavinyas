//! Sentence context for टिकाउ (adjective) and टिकाऊ (command), issue #15.

use varnavinyas_parikshak::{
    CheckOptions, Diagnostic, DiagnosticCategory, OrthographyMode, check_text_with_options,
};
use varnavinyas_prakriya::DiagnosticKind;

const RULE: &str = "PS-Saisanik-ह्रस्वदीर्घ-(ञ)-context-विशेषण";

fn options() -> impl Iterator<Item = CheckOptions> {
    [
        OrthographyMode::AcademyStrict,
        OrthographyMode::CommonEditorial,
    ]
    .into_iter()
    .flat_map(|orthography_mode| {
        [false, true].into_iter().map(move |grammar| CheckOptions {
            orthography_mode,
            grammar,
            ..CheckOptions::default()
        })
    })
}

fn hits(text: &str, options: CheckOptions) -> Vec<Diagnostic> {
    check_text_with_options(text, options)
        .into_iter()
        .filter(|d| d.incorrect == "टिकाऊ")
        .collect()
}

/// Mirrors the web editor's Fix All: high-confidence errors only.
fn fix_all(text: &str, options: CheckOptions) -> String {
    let mut diagnostics = check_text_with_options(text, options);
    diagnostics.retain(|d| d.kind == DiagnosticKind::Error && d.confidence >= 0.8);
    diagnostics.sort_by_key(|d| std::cmp::Reverse(d.span.0));
    let mut result = text.to_string();
    for d in diagnostics {
        result.replace_range(d.span.0..d.span.1, &d.correction);
    }
    result
}

#[test]
fn a_following_copula_supports_the_adjective() {
    for text in [
        "यो जुत्ता टिकाऊ छ।",
        "🙂 यो जुत्ता टिकाऊ छ।",
        "यो कपडा धेरै टिकाऊ छैन।",
        "पुराना घर टिकाऊ थिए।",
        "यो सामान टिकाऊ हो?",
        "यो जुत्ता टिकाऊ छ, त्यो सस्तो छ।",
        "यो जुत्ता पाँच वर्ष टिकाऊ हुन्छ।",
        "यो जुत्ता टिकाऊ छ",
        "नयाँ सलाई टिकाऊ छ।",
    ] {
        for options in options() {
            let found = hits(text, options);
            assert_eq!(found.len(), 1, "{text}: {found:?}");
            let d = &found[0];
            assert_eq!(d.correction, "टिकाउ", "{text}");
            assert_eq!(d.kind, DiagnosticKind::Error, "{text}");
            assert_eq!(d.category, DiagnosticCategory::HrasvaDirgha);
            assert_eq!(d.rule.code(), RULE);
            assert_eq!(&text[d.span.0..d.span.1], "टिकाऊ");

            let fixed = fix_all(text, options);
            assert_eq!(fixed, text.replace("टिकाऊ", "टिकाउ"));
            assert_eq!(fix_all(&fixed, options), fixed);
        }
    }
}

#[test]
fn an_object_or_duration_supports_the_command() {
    for text in [
        "यो सरकार पाँच वर्ष टिकाऊ।",
        "यो सरकार ५ वर्ष टिकाऊ।",
        "तिमी यसलाई टिकाऊ।",
        // The dictionary labels उनी, सबै and राजु as adjectives.
        "तिमी उनीहरूलाई टिकाऊ।",
        "तिमी सबैलाई टिकाऊ।",
        "तिमी राजुलाई टिकाऊ।",
        // Names are often missing from the dictionary.
        "तिमी दीपेशलाई टिकाऊ।",
        "यस सम्बन्धलाई धेरै वर्ष टिकाऊ!",
        "तिमी यसलाई टिकाऊ, म सघाउँछु।",
    ] {
        for options in options() {
            assert!(hits(text, options).is_empty(), "{text}");
            assert_eq!(fix_all(text, options), text);
        }
    }
}

#[test]
fn unresolved_sentences_keep_one_non_blocking_suggestion() {
    for text in [
        "टिकाऊ",
        "टिकाऊ।",
        "टिकाऊ छ।",
        // An attributive adjective and a command with a postposed name look alike.
        "यो टिकाऊ जुत्ता हो।",
        "यो जुत्ता टिकाऊ।",
        "यो जुत्ता धेरै टिकाऊ।",
        "तिमी यसलाई टिकाऊ?",
        // छ can also be the numeral six.
        "यो जुत्ता टिकाऊ छ महिना।",
        "यसलाई टिकाऊ छ।",
        "उनीहरूलाई टिकाऊ छ।",
        "सबैलाई टिकाऊ छ।",
        "राजुलाई टिकाऊ छ।",
        "दीपेशलाई टिकाऊ छ।",
        // मलाई is "cream" or "to me".
        "मलाई टिकाऊ छ।",
        // An unexplained लाई is neither an object nor evidence against one.
        "१२३लाई टिकाऊ।",
        "१२३लाई टिकाऊ छ।",
        // सलाई ("matches") only looks like an object with लाई.
        "यो सलाई टिकाऊ।",
        // Evidence from another sentence, clause, line or quotation.
        "यो जुत्ता टिकाऊ। छ।",
        "यो जुत्ता टिकाऊ, छ।",
        "यो जुत्ता टिकाऊ\nछ।",
        "यो जुत्ता, टिकाऊ छ।",
        "तिमी यसलाई। टिकाऊ।",
        "पाँच वर्ष, टिकाऊ।",
        "यो शब्द ‘टिकाऊ’ हो।",
        "यो शब्द \"टिकाऊ\" छ।",
        // Names keep the writer's spelling.
        "मेरो कुकुरको नाम टिकाऊ हो।",
        "उनी श्री टिकाऊ हुन्।",
    ] {
        for options in options() {
            let found = hits(text, options);
            assert_eq!(found.len(), 1, "{text}: {found:?}");
            assert_eq!(found[0].kind, DiagnosticKind::Ambiguous, "{text}");
            assert_eq!(found[0].correction, "टिकाउ");
            assert!(fix_all(text, options).contains("टिकाऊ"), "{text}");
        }
    }
}

#[test]
fn correct_adjectives_are_accepted() {
    for text in ["यो जुत्ता टिकाउ छ।", "यो टिकाउ जुत्ता हो।", "टिकाउ"]
    {
        for options in options() {
            assert!(
                !check_text_with_options(text, options)
                    .iter()
                    .any(|d| d.incorrect == "टिकाउ"),
                "{text}"
            );
        }
    }
}

#[test]
fn each_sentence_is_decided_alone_and_other_errors_remain() {
    let text = "हामि यसलाई टिकाऊ। यो जुत्ता टिकाऊ छ। टिकाऊ।";
    for options in options() {
        let found = hits(text, options);
        let kinds: Vec<_> = found.iter().map(|d| d.kind).collect();
        assert_eq!(kinds, [DiagnosticKind::Error, DiagnosticKind::Ambiguous]);
        assert_eq!(
            fix_all(text, options),
            "हामी यसलाई टिकाऊ। यो जुत्ता टिकाउ छ। टिकाऊ।"
        );
    }
}

#[test]
fn joiners_in_the_surrounding_words_do_not_hide_the_evidence() {
    for joiner in ['\u{200c}', '\u{200d}'] {
        let adjective = format!("यी जुत्ता टिकाऊ छन्{joiner}।");
        let command = format!("तिमी संसद्{joiner}लाई टिकाऊ।");
        for options in options() {
            let found = hits(&adjective, options);
            assert_eq!(found.len(), 1, "{adjective:?}: {found:?}");
            assert_eq!(found[0].kind, DiagnosticKind::Error, "{adjective:?}");
            assert_eq!(
                fix_all(&adjective, options),
                adjective.replace("टिकाऊ", "टिकाउ")
            );
            assert!(hits(&command, options).is_empty(), "{command:?}");
        }
    }
}
