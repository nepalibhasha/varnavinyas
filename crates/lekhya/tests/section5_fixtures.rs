use varnavinyas_lekhya::{LekhyaDiagnostic, check_punctuation};

fn assert_clean(texts: &[&str]) {
    for &text in texts {
        let diags = check_punctuation(text);
        assert!(
            diags.is_empty(),
            "Expected no punctuation diagnostics for {text:?}, got: {diags:?}"
        );
    }
}

fn assert_diag(
    text: &str,
    expected_found: &str,
    expected_replacement: &str,
    rule_fragment: &str,
) -> Vec<LekhyaDiagnostic> {
    let diags = check_punctuation(text);
    let matched = diags.iter().find(|d| {
        d.found == expected_found
            && d.expected == expected_replacement
            && d.rule.contains(rule_fragment)
    });
    assert!(
        matched.is_some(),
        "Expected ({expected_found:?} -> {expected_replacement:?}, rule~={rule_fragment:?}) for {text:?}, got: {diags:?}"
    );
    for d in &diags {
        assert_eq!(
            &text[d.span.0..d.span.1],
            d.found,
            "Diagnostic byte span mismatch in {text:?}: {d:?}"
        );
    }
    diags
}

#[test]
fn quotes_positive_and_negative() {
    assert_clean(&[
        "‘बसाइँ’ नेपाली समाजको दुःखपीडा बोकेको उपन्यास हो।",
        "उनले भनेका थिए, “मेरो विजय सुनिश्चित छ।”",
        r#"He said "Hello" and 'world'."#,
    ]);

    let double_diags = assert_diag(
        r#"उसले भन्यो, "म आज आउँदिनँ।""#,
        "\"",
        "\u{201C}",
        "दोहोरो उद्धरण",
    );
    assert_eq!(double_diags.len(), 2);
    assert_eq!(double_diags[1].expected, "\u{201D}");

    let single_diags = assert_diag("'बसाइँ' उपन्यास हो।", "'", "\u{2018}", "एकल उद्धरण");
    assert_eq!(single_diags.len(), 2);
    assert_eq!(single_diags[1].expected, "\u{2019}");

    let paren_diags = assert_diag("(\"नेपाल\")", "\"", "\u{201C}", "दोहोरो उद्धरण");
    assert_eq!(paren_diags.len(), 2);
    assert_eq!(paren_diags[1].expected, "\u{201D}");
}

#[test]
fn slash_tiryak_viram_positive_and_negative() {
    assert_clean(&[
        "तपाईं/उहाँ आउनुहुन्छ।",
        "नेपाल/भारत",
        "२०८१/०५/१२",
        "वेबसाइट https://example.com/a/b हेर्नुहोस्।",
        "foo / bar",
    ]);

    assert_diag("तिमी / उहाँ आउनुहुन्छ।", " / ", "/", "तिर्यक् विराम");
    assert_diag("तिमी /उहाँ आउनुहुन्छ।", " /", "/", "तिर्यक् विराम");
    assert_diag("तिमी/ उहाँ आउनुहुन्छ।", "/ ", "/", "तिर्यक् विराम");
}

#[test]
fn abbreviations_and_sentence_final_periods() {
    assert_clean(&[
        "अ. दु. अ. आ.ले सबैलाई सचेत गराएको छ।",
        "त्रि.वि.ले परीक्षाफल प्रकाशित गरेछ।",
        "डा. राम",
        "प्रा. डा. शर्मा",
        "वि.सं. २०८१",
        "बी.बी.सी.",
        "सी.डी.ओ.\nनेपाल",
        "१. पहिलो बुँदा",
        "१. पहिलो अर्थ। २. दोस्रो अर्थ।",
        "अर्थ: १. पहिलो; २. दोस्रो।",
        "Dr. Smith went home.",
    ]);

    assert_diag("नेपाल सुन्दर देश हो.", ".", "।", "पूर्णविराम");
    assert_diag("म यहाँ हुँ. तिमी कहाँ छौ?", ".", "।", "पूर्णविराम");
    assert_diag("हामी गयौँ.\nअर्को वाक्य।", ".", "।", "पूर्णविराम");
    assert_diag("मेरो उमेर २०. अर्को वाक्य।", ".", "।", "पूर्णविराम");
}

#[test]
fn hyphen_and_nirdeshak_positive() {
    assert_clean(&[
        "दाजु-भाइ",
        "युवा-सहभागिता",
        "नेपाल प्रज्ञा-प्रतिष्ठान",
        "उदाहरण:",
        "नेपालका ठुला नदीहरू हुन् :- कोसी, गण्डकी र कर्णाली।",
        "जस्तै– तिमी, उनी, तिनी, हामी, तपाईं आदि।",
        "संवैधा-\nनिक",
    ]);
}

#[test]
fn ellipsis_positive_and_negative() {
    assert_clean(&["त्यसपछि… के भयो?", "wait... what?"]);

    assert_diag("त्यसपछि... के भयो?", "...", "\u{2026}", "ऐजन बिन्दु");
    assert_diag("अनि....", "....", "\u{2026}", "ऐजन बिन्दु");

    let combined = assert_diag("नेपाल. र भारत...", ".", "।", "पूर्णविराम");
    assert_eq!(combined.len(), 2);
    assert_eq!(combined[1].found, "...");
    assert_eq!(combined[1].expected, "\u{2026}");
}

#[test]
fn spacing_parentheses_and_aijan_positive_and_negative() {
    assert_clean(&[
        "नेपाल सुन्दर, शान्त र विशाल देश हो।",
        "मैले तिमीलाई चिनेको छैन; चिनेर पनि के गर्नु र?",
        "तिमीहरू आज कहाँ गएका थियौ?",
        "आहा! कति सुन्दर दृश्य रहेछ।",
        "अहिले हरितगृह प्रभाव (तातोपन सञ्चित भइरहनु) ले वातावरण बिग्रन्छ।",
        "व्यासले रचना गरेको ठाउँ तनहुँ (?) हो।",
        "राम,, श्याम",
    ]);

    // Space before punctuation
    assert_diag("राम , श्याम", " ,", ",", "attach to the previous word");
    assert_diag("चिनेको छैन ; के गर्नु", " ;", ";", "attach to the previous word");
    assert_diag("के छ ?", " ?", "?", "attach to the previous word");
    assert_diag("आहा !", " !", "!", "attach to the previous word");

    // Missing space after punctuation
    assert_diag("नेपाल,भारत", ",", ", ", "followed by a space");
    assert_diag("चिनेको छैन;के गर्नु", ";", "; ", "followed by a space");
    assert_diag("के छ?तिमी", "?", "? ", "followed by a space");
    assert_diag("आहा!सुन्दर", "!", "! ", "followed by a space");

    // Spaced aijan pair
    assert_diag("राम , , श्याम", ", ,", ",,", "ऐजन");

    // Unbalanced parentheses
    assert_diag("नेपाल (सुन्दर देश हो।", "(", "()", "कोष्ठक");
    assert_diag("नेपाल) सुन्दर देश हो।", ")", "()", "कोष्ठक");
}
