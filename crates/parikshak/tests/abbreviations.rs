use varnavinyas_parikshak::{CheckOptions, OrthographyMode, check_text_with_options, check_word};

#[test]
fn source_approved_dotted_initials_are_preserved_in_both_modes() {
    for mode in [
        OrthographyMode::AcademyStrict,
        OrthographyMode::CommonEditorial,
    ] {
        for text in [
            "बी.बी.सी.",
            "सी.डी.ओ.\nनेपाल",
            "बी.बी.सी. समाचार प्रसारण गर्छ।",
            "सी.डी.ओ. कार्यालय खुला छ।",
            "एस.एल.सी. परीक्षा भयो।",
            "🙂 ‘बी.बी.सी.’ समाचार",
            "त्रि.वि.ले परीक्षा लियो।",
        ] {
            let diagnostics = check_text_with_options(
                text,
                CheckOptions {
                    orthography_mode: mode,
                    ..CheckOptions::default()
                },
            );
            assert!(diagnostics.is_empty(), "{text}: {diagnostics:?}");
        }
    }
}

#[test]
fn abbreviation_guard_does_not_hide_surrounding_errors() {
    let text = "हामि बी.बी.सी. समाचार पढ्छौँ.\n";
    let diagnostics = check_text_with_options(text, CheckOptions::default());
    assert!(
        diagnostics
            .iter()
            .any(|d| d.incorrect == "हामि" && d.correction == "हामी")
    );
    assert!(
        diagnostics
            .iter()
            .any(|d| d.incorrect == "." && d.correction == "।")
    );
    for diagnostic in diagnostics {
        assert_eq!(
            &text[diagnostic.span.0..diagnostic.span.1],
            diagnostic.incorrect
        );
        assert_ne!(diagnostic.incorrect, "सी");
    }
    // Standalone ordinary words still use the word rules; protection is contextual.
    assert_eq!(check_word("सी").unwrap().correction, "सि");
}

#[test]
fn joined_ps_abbreviations_normalize_vowels_and_preserve_canonical_forms() {
    for (wrong, expected) in [
        ("बीबीसी", "बिबिसी"),
        ("सीडीओ", "सिडिओ"),
        ("सीडिओ", "सिडिओ"),
        ("यूनेस्को", "युनेस्को"),
        ("यूनिसेफ", "युनिसेफ"),
        ("युनीसेफ", "युनिसेफ"),
        ("पीएचडी", "पिएचडी"),
        ("बीबीसीले", "बिबिसीले"),
        ("यूनेस्कोको", "युनेस्कोको"),
    ] {
        let diag = check_word(wrong).unwrap_or_else(|| panic!("expected diagnostic for {wrong}"));
        assert_eq!(diag.correction, expected, "{wrong}");
        assert_eq!(diag.rule.code(), "3(क)-PS-Saisanik-(छ)", "{wrong}");
        assert_eq!(
            diag.category,
            varnavinyas_parikshak::DiagnosticCategory::HrasvaDirgha
        );
    }

    for canonical in ["बिबिसी", "सिडिओ", "युनेस्को", "युनिसेफ", "पिएचडी"]
    {
        assert!(
            check_word(canonical).is_none(),
            "canonical joined abbreviation {canonical} should not be flagged"
        );
        let analysis = varnavinyas_prakriya::analyze(canonical);
        assert!(analysis.is_correct, "{canonical}");
        assert!(
            analysis
                .rule_notes
                .iter()
                .any(|note| note.rule.code() == "3(क)-PS-Saisanik-(छ)"),
            "expected accepted-form note for {canonical}: {analysis:?}"
        );
    }
}

#[test]
fn dotted_ps_abbreviations_normalize_reviewed_vowels_without_affecting_nepali_abbreviations() {
    for (text, wrong, expected) in [
        ("बि.बि.सि. समाचार", "बि.बि.सि.", "बी.बी.सी."),
        ("🙂 ‘बि.बि.सी.’ समाचार", "बि.बि.सी.", "बी.बी.सी."),
        ("सि.डि.ओ. कार्यालय खुला छ।", "सि.डि.ओ.", "सी.डी.ओ."),
        ("पि.एच.डि. उपाधि", "पि.एच.डि.", "पी.एच.डी."),
        ("बि.बि.सि.ले समाचार भन्यो।", "बि.बि.सि.", "बी.बी.सी."),
    ] {
        let diagnostics = check_text_with_options(text, CheckOptions::default());
        assert_eq!(diagnostics.len(), 1, "{text}: {diagnostics:?}");
        let d = &diagnostics[0];
        assert_eq!(d.incorrect, wrong, "{text}");
        assert_eq!(d.correction, expected, "{text}");
        assert_eq!(&text[d.span.0..d.span.1], wrong, "{text}");
        assert_eq!(d.rule.code(), "3(क)-PS-Saisanik-(छ)", "{text}");
        assert_eq!(
            d.category,
            varnavinyas_parikshak::DiagnosticCategory::HrasvaDirgha
        );
    }

    for nepali_abbr in ["त्रि.वि.ले परीक्षा लियो।", "वि.सं. २०८१।", "प्रा.लि. दर्ता भयो।"]
    {
        let diagnostics = check_text_with_options(nepali_abbr, CheckOptions::default());
        assert!(diagnostics.is_empty(), "{nepali_abbr}: {diagnostics:?}");
    }
}

#[test]
fn bracketed_dictionary_abbreviations_preserve_short_tokens_and_keep_prose_checks() {
    for abbr in ["[लि.]", "[सं.]", "[रू.]", "[अङ्.]", "[प्रा.]", "(वि.)"]
    {
        let diagnostics = check_text_with_options(abbr, CheckOptions::default());
        assert!(
            diagnostics.is_empty(),
            "Bracketed abbreviation {abbr} must produce no diagnostics, got: {diagnostics:?}"
        );
    }

    let mixed = check_text_with_options("[सं. द्वीतीय]", CheckOptions::default());
    assert!(
        mixed
            .iter()
            .any(|d| d.incorrect == "द्वीतीय" && d.correction == "द्वितीय"),
        "Expected द्वीतीय -> द्वितीय inside brackets, got: {mixed:?}"
    );

    let prose = check_text_with_options("हामि बी.बी.सी. समाचार पढ्छौँ.\n", CheckOptions::default());
    assert!(
        prose
            .iter()
            .any(|d| d.incorrect == "हामि" && d.correction == "हामी"),
        "Expected हामि -> हामी, got: {prose:?}"
    );
    assert!(
        prose
            .iter()
            .any(|d| d.incorrect == "." && d.correction == "।"),
        "Expected prose . -> ।, got: {prose:?}"
    );
}
