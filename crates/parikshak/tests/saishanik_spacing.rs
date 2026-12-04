use varnavinyas_parikshak::{CheckOptions, OrthographyMode, check_text, check_text_with_options};

fn assert_has_rewrite(text: &str, incorrect: &str, correction: &str, explanation_fragment: &str) {
    let diags = check_text(text);
    let diag = diags
        .iter()
        .find(|d| d.incorrect == incorrect && d.correction == correction)
        .unwrap_or_else(|| {
            panic!("Expected {incorrect} -> {correction} in {text:?}, got: {diags:?}")
        });
    assert!(
        diag.explanation.contains(explanation_fragment),
        "Expected {explanation_fragment:?} for {incorrect} -> {correction}, got: {diag:?}"
    );
    assert_eq!(&text[diag.span.0..diag.span.1], incorrect);
}

#[test]
fn saishanik_comparison_splits_cover_source_inflections_and_lexicon_joined_forms() {
    for (incorrect, correction) in [
        // Source examples from PS-Saisanik 5(आ)(झ)
        ("डोल्माजस्तो", "डोल्मा जस्तो"),
        ("पहाडजत्रा", "पहाड जत्रा"),
        ("उनीजस्तै", "उनी जस्तै"),
        ("बताएजस्तै", "बताए जस्तै"),
        ("देखाएजसरी", "देखाए जसरी"),
        // Inflected feminine / singular variants
        ("डोल्माजस्ती", "डोल्मा जस्ती"),
        ("अणुजत्रो", "अणु जत्रो"),
        // Lexicon-attested joined comparison forms that PS-Saisanik still splits
        ("अँगारजस्तो", "अँगार जस्तो"),
        ("अमृतजस्तै", "अमृत जस्तै"),
        ("आँखाजस्ता", "आँखा जस्ता"),
    ] {
        assert_has_rewrite(incorrect, incorrect, correction, "पदवियोग (झ)");
    }

    // Negative guards: lexicalized -जस्ती words and standalone comparison particles.
    for safe in [
        "जबरजस्ती",
        "जोरजबरजस्ती",
        "जोरजबर्जस्ती",
        "जबरजस्तीले",
        "जस्तो",
        "जत्रा",
        "जसरी",
    ] {
        let diags = check_text(safe);
        assert!(
            diags.iter().all(|d| !d.explanation.contains("पदवियोग (झ)")),
            "{safe} must not emit comparison split, got: {diags:?}"
        );
    }
}

#[test]
fn saishanik_swarup_joins_cover_all_source_examples_and_guards() {
    for (incorrect, correction) in [
        ("परिणाम स्वरूप", "परिणामस्वरूप"),
        ("प्रमाण स्वरूप", "प्रमाणस्वरूप"),
        ("उपहार स्वरूप", "उपहारस्वरूप"),
        ("फल स्वरूप", "फलस्वरूप"),
    ] {
        assert_has_rewrite(incorrect, incorrect, correction, "पदयोग (ङ)");
    }

    for clean in ["परिणामस्वरूप", "फलस्वरूप", "किताब स्वरूप"]
    {
        let diags = check_text(clean);
        assert!(
            diags.is_empty(),
            "Expected no diagnostics for {clean}, got: {diags:?}"
        );
    }
}

#[test]
fn saishanik_middle_name_joins_cover_attested_examples_and_guards() {
    for (incorrect, correction) in [
        ("हर्क बहादुर बुढाथोकी", "हर्कबहादुर बुढाथोकी"),
        ("श्याम प्रसाद भट्टराई", "श्यामप्रसाद भट्टराई"),
        ("लक्ष्मी नारायण चौधरी", "लक्ष्मीनारायण चौधरी"),
        ("सुरेश राज पाण्डे", "सुरेशराज पाण्डे"),
        ("राम कुमारी महतो", "रामकुमारी महतो"),
        ("लक्ष्मी प्रसाद देवकोटा", "लक्ष्मीप्रसाद देवकोटा"),
        ("लेख नाथ पौड्याल", "लेखनाथ पौड्याल"),
    ] {
        assert_has_rewrite(incorrect, incorrect, correction, "पदयोग (ञ)");
    }

    for text in [
        "एक दिन दुई",
        "एक छाक दुध",
        "एक दिन दुई छाक",
        "देव देवी मन्दिर",
        "दरिद्र नारायण सेवा",
        "नेपाल सरकार विभाग",
        "लक्ष्मी\nप्रसाद देवकोटा",
    ] {
        let diags = check_text(text);
        assert!(
            diags.iter().all(|d| !d.explanation.contains("पदयोग (ञ)")),
            "{text:?} must not trigger middle-name join, got: {diags:?}"
        );
    }
}

#[test]
fn saishanik_ekarthi_compound_joins_cover_source_examples_and_guards() {
    for (incorrect, correction) in [
        ("कीर्ति पुर", "कीर्तिपुर"),
        ("थान कोट", "थानकोट"),
        ("नगर कोट", "नगरकोट"),
        ("भक्त पुर", "भक्तपुर"),
        ("ललित पुर", "ललितपुर"),
        ("विश्व विद्यालय", "विश्वविद्यालय"),
        ("शिक्षा मन्त्री", "शिक्षामन्त्री"),
        ("शुभ कामना", "शुभकामना"),
        ("प्रधान मन्त्री", "प्रधानमन्त्री"),
        ("शुभ यात्रा", "शुभयात्रा"),
    ] {
        assert_has_rewrite(incorrect, incorrect, correction, "पदयोग (ट)");
    }

    for clean in [
        "कीर्तिपुर",
        "विश्वविद्यालय",
        "प्रधानमन्त्री",
        "शुभकामना",
        "शुभ समाचार",
    ] {
        let diags = check_text(clean);
        assert!(
            diags.is_empty(),
            "Expected no diagnostics for {clean}, got: {diags:?}"
        );
    }
}

#[test]
fn saishanik_institutional_and_title_splits_cover_lexicon_and_source_examples() {
    // Lexicon-attested joined institutional forms that PS-Saisanik splits
    for (incorrect, correction) in [
        ("नेपालसरकार", "नेपाल सरकार"),
        ("परराष्ट्रमन्त्रालय", "परराष्ट्र मन्त्रालय"),
        ("समाजसेवा", "समाज सेवा"),
        ("मानवअधिकार", "मानव अधिकार"),
        ("संविधानसभा", "संविधान सभा"),
        ("संसद्भवन", "संसद् भवन"),
        ("शिक्षाविभाग", "शिक्षा विभाग"),
        ("सुरक्षाव्यवस्था", "सुरक्षा व्यवस्था"),
        ("फलफूलपसल", "फलफूल पसल"),
        ("यातायातविभाग", "यातायात विभाग"),
    ] {
        assert_has_rewrite(incorrect, incorrect, correction, "पदवियोग (ख)");
    }

    // Reviewed non-split service/system compounds remain clean
    for safe in ["वायुसेवा", "जनसेवा", "लोकसेवा", "राज्यव्यवस्था"]
    {
        assert!(check_text(safe).is_empty(), "{safe}");
    }

    // All 8 source title-name splits under PS-Saisanik 5(आ)(ञ)
    for (incorrect, correction) in [
        ("मुगुजिल्ला", "मुगु जिल्ला"),
        ("राराताल", "रारा ताल"),
        ("कोसीनदी", "कोसी नदी"),
        ("गुरुङजाति", "गुरुङ जाति"),
        ("नारीसमाज", "नारी समाज"),
        ("शिक्षकवर्ग", "शिक्षक वर्ग"),
        ("बुद्धधर्म", "बुद्ध धर्म"),
        ("माघमहिना", "माघ महिना"),
    ] {
        let diags = check_text(incorrect);
        let diag = diags
            .iter()
            .find(|d| d.incorrect == incorrect && d.correction == correction)
            .unwrap_or_else(|| panic!("Expected {incorrect} -> {correction}, got: {diags:?}"));
        assert!(
            diag.explanation.contains("पदवियोग (ञ)") || diag.explanation.contains("पदवियोग-१२"),
            "Expected title-name split explanation for {incorrect}, got: {diag:?}"
        );
    }
}

#[test]
fn saishanik_namik_kriya_gari_jana_reduplication_nipat_and_multiword_splits() {
    // Nominal-verb splits under पदवियोग (घ)
    for (incorrect, correction) in [
        ("थाहापाउनु", "थाहा पाउनु"),
        ("मायागर्नु", "माया गर्नु"),
        ("देखापर्नु", "देखा पर्नु"),
        ("सिद्धगर्नु", "सिद्ध गर्नु"),
        ("मनपर्नु", "मन पर्नु"),
        ("उजुरगर्नु", "उजुर गर्नु"),
        ("हामफाल्नु", "हाम फाल्नु"),
    ] {
        assert_has_rewrite(incorrect, incorrect, correction, "पदवियोग (घ)");
    }

    // Manner -गरी splits under पदवियोग (ङ) + negative lexical noun guards
    for (incorrect, correction) in [
        ("बुझिनेगरी", "बुझिने गरी"),
        ("ढिलोगरी", "ढिलो गरी"),
        ("सजिलोगरी", "सजिलो गरी"),
        ("देखिनेगरी", "देखिने गरी"),
        ("सुनिनेगरी", "सुनिने गरी"),
    ] {
        assert_has_rewrite(incorrect, incorrect, correction, "पदवियोग (ङ)");
    }
    for safe in ["नगरी", "पगरी"] {
        assert!(
            check_text(safe)
                .iter()
                .all(|d| !d.explanation.contains("पदवियोग (ङ)")),
            "{safe} must not split as गरी manner"
        );
    }

    // जना splits under पदवियोग (छ) + lexicalized negative guards
    for (incorrect, correction) in [
        ("आठजना", "आठ जना"),
        ("दशजना", "दश जना"),
        ("पाँचजना", "पाँच जना"),
    ] {
        assert_has_rewrite(incorrect, incorrect, correction, "पदवियोग (छ)");
    }
    for safe in ["योजना", "सिर्जना", "व्यञ्जना", "गर्जना"]
    {
        assert!(
            check_text(safe)
                .iter()
                .all(|d| !d.explanation.contains("पदवियोग (छ)")),
            "{safe} must not split as जना"
        );
    }

    // Meaningful reduplication (सार्थक द्वित्व) splits under पदवियोग (ग) + guards
    for (incorrect, correction) in [
        ("जहाँजहाँ", "जहाँ जहाँ"),
        ("जोजो", "जो जो"),
        ("जेजे", "जे जे"),
        ("केके", "के के"),
        ("जुनजुन", "जुन जुन"),
        ("जतिजति", "जति जति"),
        ("वनवन", "वन वन"),
        ("सडकसडक", "सडक सडक"),
        ("राम्रोराम्रो", "राम्रो राम्रो"),
        ("हुन्छहुन्छ", "हुन्छ हुन्छ"),
        ("बस्योबस्यो", "बस्यो बस्यो"),
        ("हिँड्योहिँड्यो", "हिँड्यो हिँड्यो"),
    ] {
        assert_has_rewrite(incorrect, incorrect, correction, "पदवियोग (ग)");
    }
    // Lexicalized/onomatopoeic reduplicated headwords stay unsplit.
    for safe in [
        "फनफन",
        "चटचट",
        "चमचम",
        "हिक्कहिक्क",
        "कोको",
        "कुनकुन",
        "मिठोमिठो",
    ] {
        assert!(
            check_text(safe)
                .iter()
                .all(|d| !d.explanation.contains("पदवियोग (ग)")),
            "{safe} must not split as सार्थक द्वित्व"
        );
    }

    // Nipat splits under पदवियोग (च) + whole-word guards
    for (text, incorrect, correction) in [
        ("त्योत गयो।", "त्योत", "त्यो त"),
        ("ऊनि जान्छ।", "ऊनि", "ऊ नि"),
        ("हरिझैँ देखियो।", "हरिझैँ", "हरि झैँ"),
        ("रामनै चिकित्सक हो।", "रामनै", "राम नै"),
        ("बहिनीपो आई।", "बहिनीपो", "बहिनी पो"),
        ("दीपकचाहिँ रिसायो।", "दीपकचाहिँ", "दीपक चाहिँ"),
        ("तिमी घर जाऊत।", "जाऊत", "जाऊ त"),
        ("ऊ कहिले आउँछखै?", "आउँछखै", "आउँछ खै"),
    ] {
        assert_has_rewrite(text, incorrect, correction, "पदवियोग (च)");
    }
    for safe in ["कुनै", "मन", "मत", "मोडल", "तँ", "भने"] {
        assert!(
            check_text(safe)
                .iter()
                .all(|d| !d.explanation.contains("पदवियोग (च)")),
            "{safe} must not split as निपात"
        );
    }

    // Multi-word samasa splits under पदवियोग (ट) across both orthography modes
    for mode in [
        OrthographyMode::AcademyStrict,
        OrthographyMode::CommonEditorial,
    ] {
        let options = CheckOptions {
            orthography_mode: mode,
            ..Default::default()
        };
        for (incorrect, correction) in [
            ("नेपालपत्रकारमहासङ्घ", "नेपाल पत्रकार महासङ्घ"),
            ("नेपालप्रज्ञाप्रतिष्ठान", "नेपाल प्रज्ञा-प्रतिष्ठान"),
            ("मानवअधिकारआयोग", "मानव अधिकार आयोग"),
            ("लोकसेवाआयोग", "लोक सेवा आयोग"),
            ("अख्तियारदुरुपयोगअनुसन्धानआयोग", "अख्तियार दुरुपयोग अनुसन्धान आयोग"),
            ("नेपालविद्युत्प्राधिकरण", "नेपाल विद्युत् प्राधिकरण"),
        ] {
            let diags = check_text_with_options(incorrect, options);
            assert!(
                diags
                    .iter()
                    .any(|d| d.incorrect == incorrect && d.correction == correction),
                "Expected {incorrect} -> {correction} in {mode:?}, got: {diags:?}"
            );
        }
    }
}

#[test]
fn saishanik_bound_element_padayog_joins_and_guards() {
    for (incorrect, correction) in [
        ("एकता बद्ध", "एकताबद्ध"),
        ("समय बद्ध", "समयबद्ध"),
        ("बल पूर्वक", "बलपूर्वक"),
        ("सन्तोष जनक", "सन्तोषजनक"),
        ("विकास शील", "विकासशील"),
        ("कार्य रत", "कार्यरत"),
        ("शिक्षा प्रद", "शिक्षाप्रद"),
    ] {
        assert_has_rewrite(incorrect, incorrect, correction, "पदयोग (घ)");
    }

    for clean in ["किताब बद्ध", "गाउँ शील", "एकताबद्ध", "समयबद्ध", "रामको जनक"]
    {
        let diags = check_text(clean);
        assert!(
            diags.iter().all(|d| !d.explanation.contains("पदयोग (घ)")),
            "Expected no bound-element join for {clean}, got: {diags:?}"
        );
    }
}

#[test]
fn jana_split_does_not_shift_pass_tags_for_later_overlap_arbitration() {
    let text = "हरुजना ऊनि";
    let diags = check_text(text);

    let harujana: Vec<_> = diags.iter().filter(|d| d.incorrect == "हरुजना").collect();
    assert_eq!(
        harujana.len(),
        1,
        "Expected single resolved diagnostic for हरुजना, got: {diags:?}"
    );
    assert_eq!(harujana[0].correction, "हरू जना");

    let uuni: Vec<_> = diags.iter().filter(|d| d.incorrect == "ऊनि").collect();
    assert_eq!(
        uuni.len(),
        1,
        "Expected single arbitrated diagnostic for ऊनि, got: {diags:?}"
    );
}

#[test]
fn lexical_verbs_adjectives_two_word_compounds_and_headword_particles_stay_unsplit() {
    for protected in [
        "छपाउनु",
        "चपाउनु",
        "तड्पाउनु",
        "उत्ताल",
        "प्रज्ञाप्रतिष्ठान",
        "धुकधुक्या",
    ] {
        let diags = check_text(protected);
        assert!(
            diags.is_empty(),
            "Expected no split or error for attested lexical form {protected:?}, got: {diags:?}"
        );
    }

    for (incorrect, correction, fragment) in [
        ("कामगर्नु", "काम गर्नु", "पदवियोग (घ)"),
        ("दुःखपाउनु", "दुःख पाउनु", "पदवियोग (घ)"),
        ("फेवाताल", "फेवा ताल", "पदवियोग"),
        ("नेपालप्रज्ञाप्रतिष्ठान", "नेपाल प्रज्ञा-प्रतिष्ठान", "पदवियोग (ट)"),
        ("आउँछखै?", "आउँछ खै", "पदवियोग (च)"),
        ("गयोक्या?", "गयो क्या", "पदवियोग (च)"),
    ] {
        let diags = check_text(incorrect);
        assert!(
            diags
                .iter()
                .any(|d| d.correction == correction && d.explanation.contains(fragment)),
            "Expected positive control {incorrect} -> {correction}, got: {diags:?}"
        );
    }
}

#[test]
fn double_case_kama_nouns_and_double_vibhakti_splits_do_not_loop() {
    for clean in [
        "मौकामा",
        "इलाकामा",
        "भाकामा",
        "तालिकामा",
        "नौकामा",
        "नाकामा",
        "ढोकामा",
        "मेरा मा",
    ] {
        let diags = check_text(clean);
        assert!(
            diags.is_empty(),
            "Expected no diagnostic for {clean:?}, got: {diags:?}"
        );
    }

    let double_case = check_text("रामकामा");
    assert_eq!(double_case.len(), 1, "got: {double_case:?}");
    assert_eq!(double_case[0].correction, "रामका मा");
    assert!(
        check_text(&double_case[0].correction).is_empty(),
        "Re-checking रामका मा must not loop back into रामकामा"
    );

    let noun_join = check_text("मौका मा");
    assert_eq!(noun_join.len(), 1, "got: {noun_join:?}");
    assert_eq!(noun_join[0].correction, "मौकामा");
    assert!(
        check_text(&noun_join[0].correction).is_empty(),
        "Re-checking मौकामा must stay clean without splitting into मौका मा"
    );
}

#[test]
fn conjunctions_and_function_words_do_not_host_namayogi_or_vibhakti_joins() {
    for clean in ["बाहिर र भित्रबाट", "घर वा बाहिरबाट", "ऊ आयो तर भित्र पस्यो।"]
    {
        let diags = check_text(clean);
        assert!(
            diags.is_empty(),
            "Conjunction phrase {clean:?} must not trigger padayog join, got: {diags:?}"
        );
    }

    for (incorrect, correction) in [
        ("घर भित्र", "घरभित्र"),
        ("कोठा भित्र बाट", "कोठाभित्रबाट"),
        ("म सँग", "मसँग"),
        ("आज्ञा अनुसार", "आज्ञाअनुसार"),
    ] {
        assert_has_rewrite(incorrect, incorrect, correction, "पदयोग-४");
    }
}

#[test]
fn title_name_splits_respect_reviewed_inventory_and_protect_lexical_compound_headwords() {
    for protected in [
        "करताल",
        "करतालको",
        "हरिताल",
        "हरितालमा",
        "जनजाति",
        "जनजातिको",
        "गुणधर्म",
        "गुणधर्मले",
        "गृहजिल्ला",
        "गृहजिल्लामा",
        "उपनदी",
        "कुलधर्म",
        "अस्पताल",
    ] {
        let diags = check_text(protected);
        assert!(
            diags.is_empty(),
            "Attested lexical compound noun {protected:?} must not split, got: {diags:?}"
        );
    }

    for (incorrect, correction) in [
        ("फेवाताल", "फेवा ताल"),
        ("फेवातालमा", "फेवा तालमा"),
        ("राराताल", "रारा ताल"),
        ("बुद्धधर्म", "बुद्ध धर्म"),
        ("मुगुजिल्ला", "मुगु जिल्ला"),
        ("कास्कीजिल्ला", "कास्की जिल्ला"),
        ("कोसीनदी", "कोसी नदी"),
        ("गुरुङजाति", "गुरुङ जाति"),
        ("नारीसमाज", "नारी समाज"),
        ("शिक्षकवर्ग", "शिक्षक वर्ग"),
        ("माघमहिना", "माघ महिना"),
        ("ललितपुरजिल्ला", "ललितपुर जिल्ला"),
        ("कर्णालीनदी", "कर्णाली नदी"),
    ] {
        let diags = check_text(incorrect);
        let diag = diags
            .iter()
            .find(|d| d.incorrect == incorrect && d.correction == correction)
            .unwrap_or_else(|| panic!("Expected {incorrect} -> {correction}, got: {diags:?}"));
        assert!(
            diag.explanation.contains("पदवियोग (ञ)") || diag.explanation.contains("पदवियोग-१२"),
            "Expected title-name split explanation for {incorrect}, got: {diag:?}"
        );
    }
}

#[test]
fn noun_headwords_before_namayogi_do_not_cycle_between_join_and_split() {
    let diags = check_text("डिकोभन्दा");
    assert!(
        diags.is_empty(),
        "Noun headword + namayogi डिकोभन्दा must remain unsplit, got: {diags:?}"
    );

    let join = check_text("डिको भन्दा");
    assert_eq!(
        join.len(),
        1,
        "Expected डिको भन्दा -> डिकोभन्दा, got: {join:?}"
    );
    assert_eq!(join[0].correction, "डिकोभन्दा");
    assert!(
        check_text(&join[0].correction).is_empty(),
        "डिको भन्दा -> डिकोभन्दा must be idempotent"
    );

    for (incorrect, correction) in [
        ("रामकोभन्दा", "रामको भन्दा"),
        ("घरकोमाथि", "घरको माथि"),
        ("तिमीलेभन्दा", "तिमीले भन्दा"),
    ] {
        assert_has_rewrite(incorrect, incorrect, correction, "पदवियोग (क)");
    }
}
