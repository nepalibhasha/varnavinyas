use varnavinyas_parikshak::{CheckOptions, OrthographyMode, check_text, check_text_with_options};

fn assert_clean_texts(label: &str, samples: &[&str]) {
    for &sample in samples {
        let diags = check_text(sample);
        assert!(
            diags.is_empty(),
            "{label}: expected valid Academy sample {sample:?} to emit no diagnostics, got {diags:?}"
        );
    }
}

fn assert_has_text_fix(
    label: &str,
    text: &str,
    expected_correction: &str,
    expected_fragment: &str,
) {
    let diags = check_text(text);
    assert!(
        diags.iter().any(|d| {
            d.correction == expected_correction
                && (d.rule.code().contains(expected_fragment)
                    || d.explanation.contains(expected_fragment))
        }),
        "{label}: expected correction {expected_correction:?} mentioning {expected_fragment:?} in {text:?}, got {diags:?}"
    );
}

#[test]
fn subsection_sampling_3gha_padayog_and_padabiyog() {
    // Academy 3(घ) पदयोग १..११ accepted baseline samples.
    assert_clean_texts(
        "3(घ)-पदयोग-1..11",
        &[
            "अभिमान गर।",         // 1: उपसर्ग (generalized split-prefix join TODO)
            "रामज्यू आउनुभयो।",      // 2: प्रत्यय (ज्यू)
            "रामले पढ्यो।",         // 3: विभक्ति
            "घरभित्र पस्यो।",       // 4: नामयोगी
            "गाईगोठ सफा छ।",      // 5: समस्त शब्द (generalized samasta join TODO)
            "झैझगडा नगर्।",         // 6: निरर्थक द्वित्व (generalized nirarthak join TODO)
            "ऊ खाँदैन।",            // 7: अकरण न (generalized akaran join TODO)
            "काम गरिसक्यो।",       // 8: मिलित क्रियापद (generalized milit kriya TODO)
            "ऊ आउँछ किनभने काम छ।", // 9: संयोजक
            "तीनओटा किताब छ।",    // 10: ओटा/वर्ग/सम्बन्धी (generalized join TODO)
            // 11: तुलनात्मक पद — PS-Saisanik पदवियोग (झ) overrides Notices जस्तै join; सरह stays joined.
            "चन्द्र जस्तै मुहार छ।",
            "बुद्धिसरह बल छ।",
        ],
    );

    // Implemented पदयोग probes (subrules 2, 3, 4, 9, 11 + PS-Saisanik पदयोग घ/ङ/ञ/ट).
    assert_has_text_fix("3(घ)-पदयोग-2", "गुरु ज्यू", "गुरुज्यू", "3(घ)-पदयोग-२");
    assert_has_text_fix("3(घ)-पदयोग-3", "राम ले", "रामले", "3(घ)-पदयोग-३");
    assert_has_text_fix("3(घ)-पदयोग-4", "घर भित्र", "घरभित्र", "3(घ)-पदयोग-४");
    assert_has_text_fix("3(घ)-पदयोग-9", "किन भने", "किनभने", "3(घ)-पदयोग-९");
    assert_has_text_fix("3(घ)-पदयोग-11", "बुद्धि सरह", "बुद्धिसरह", "3(घ)-पदयोग-११");
    assert_has_text_fix("PS-पदयोग-(घ)", "समय बद्ध", "समयबद्ध", "पदयोग (घ)");
    assert_has_text_fix("PS-पदयोग-(ङ)", "परिणाम स्वरूप", "परिणामस्वरूप", "पदयोग (ङ)");
    assert_has_text_fix(
        "PS-पदयोग-(ञ)",
        "लक्ष्मी प्रसाद देवकोटा",
        "लक्ष्मीप्रसाद देवकोटा",
        "पदयोग (ञ)",
    );
    assert_has_text_fix("PS-पदयोग-(ट)", "शुभ कामना", "शुभकामना", "पदयोग (ट)");

    // Academy 3(घ) पदवियोग १..१३ accepted baseline samples.
    assert_clean_texts(
        "3(घ)-पदवियोग-1..13",
        &[
            "भाइ किताब बोक्छ।",     // 1: प्रत्येक शब्द अलग (broad baseline principle)
            "उसका अगाडि बस।",      // 2: विभक्तिपछि नामयोगी
            "देशका लागि काम गर।",   // 3: लागि/निम्ति र दोहोरो विभक्ति
            "तिमी नै आऊ।",          // 4: निपात
            "न तिमी आयौ न ऊ आयो।", // 5: न संयोजक (generalized split TODO)
            "ऊ जाँदै छ।",            // 6: अपूर्ण/पूर्ण पक्ष
            "ऊ खाने छ।",            // 7: ने छ भविष्यत्
            "पढ्नु नै पर्छ।",          // 8: संयुक्त क्रियाबिच निपात (generalized split TODO)
            "म जानु छ।",            // 9: नु/न पछि क्रियापद
            "घर घर पुग्यौँ।",         // 10: सार्थक द्वित्व
            "चार जना आए।",         // 11: जना/थरी कोटिकर (जना split implemented below)
            "कास्की जिल्ला सुन्दर छ।", // 12: शीर्ष नाम
            "खाने पानी सफा छ।",     // 13: विशेषण र नाम (generalized syntax split TODO)
        ],
    );

    // Implemented पदवियोग probes (subrules 2, 3, 4, 6, 7, 9, 10, 12 + PS-Saisanik पदवियोग).
    assert_has_text_fix("3(घ)-पदवियोग-2", "रामकोभन्दा", "रामको भन्दा", "पदवियोग");
    assert_has_text_fix("3(घ)-पदवियोग-3", "देशकालागि", "देशका लागि", "पदवियोग-३");
    assert_has_text_fix("3(घ)-पदवियोग-3-nimti", "मेरोनिम्ति", "मेरो निम्ति", "पदवियोग-३");
    assert_has_text_fix("3(घ)-पदवियोग-4", "बहिनीपो", "बहिनी पो", "पदवियोग (च)");
    assert_has_text_fix("3(घ)-पदवियोग-6", "आएकोछ", "आएको छ", "पदवियोग-६");
    assert_has_text_fix("3(घ)-पदवियोग-7", "खानेछ", "खाने छ", "पदवियोग-७");
    assert_has_text_fix("3(घ)-पदवियोग-9", "आउनसक्छ", "आउन सक्छ", "पदवियोग-९");
    assert_has_text_fix("3(घ)-पदवियोग-10", "वनवन", "वन वन", "पदवियोग (ग)");
    assert_has_text_fix("3(घ)-पदवियोग-12", "कोसीनदी", "कोसी नदी", "3(घ)");
    assert_has_text_fix("PS-पदवियोग-(ख)", "नेपालसरकार", "नेपाल सरकार", "पदवियोग (ख)");
    assert_has_text_fix("PS-पदवियोग-(घ)", "थाहापाउनु", "थाहा पाउनु", "पदवियोग (घ)");
    assert_has_text_fix("PS-पदवियोग-(झ)", "डोल्माजस्तो", "डोल्मा जस्तो", "पदवियोग (झ)");
    assert_has_text_fix(
        "PS-पदवियोग-(ट)",
        "लोकसेवाआयोग",
        "लोक सेवा आयोग",
        "पदवियोग (ट)",
    );
}

#[test]
fn subsection_sampling_section4_and_section5() {
    // Section 4(क) word-level table + Section 4(ख)/(ग) style + Section 5 punctuation.
    assert_has_text_fix("Section-4(क)", "अत्याधिक काम भयो।", "अत्यधिक", "Section 4");
    assert_has_text_fix("Section-5", "नेपाल सुन्दर देश हो.", "।", "Section 5");

    let grammar_opts = CheckOptions {
        orthography_mode: OrthographyMode::AcademyStrict,
        grammar: true,
        ..Default::default()
    };
    let style_diags = check_text_with_options("कार्यक्रमको सम्बन्धमा चर्चा भयो।", grammar_opts);
    assert!(
        style_diags
            .iter()
            .any(|d| d.correction == "कार्यक्रमका सम्बन्धमा"),
        "Section 4(ख) phrase style should suggest कार्यक्रमका सम्बन्धमा, got: {style_diags:?}"
    );
}
