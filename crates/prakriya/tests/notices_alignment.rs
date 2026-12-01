use std::collections::BTreeSet;

use varnavinyas_prakriya::derive;

/// Baseline contradictions between Notice examples and current engine behavior.
///
/// This list is an explicit debt register. The test fails if:
/// - a new contradicted example appears (regression), or
/// - an existing contradiction disappears (behavior changed) without updating this file.
const KNOWN_NOTICE_EXAMPLE_CONTRADICTIONS: &[&str] = &[];

fn is_devanagari_token(s: &str) -> bool {
    let mut has_devanagari = false;
    for ch in s.chars() {
        let code = ch as u32;
        if (0x0900..=0x097F).contains(&code) {
            has_devanagari = true;
        } else if ch.is_ascii_whitespace() || matches!(ch, '-' | '+' | '/') {
            continue;
        } else {
            return false;
        }
    }
    has_devanagari
}

fn parse_examples(rhs: &str) -> Vec<String> {
    rhs.split('।')
        .flat_map(|part| part.split(','))
        .filter_map(|raw| {
            let t = raw
                .trim()
                .trim_matches('(')
                .trim_matches(')')
                .trim_matches('"')
                .trim_matches('“')
                .trim_matches('”')
                .trim_matches('‘')
                .trim_matches('’')
                .trim_matches('*')
                .trim()
                .trim_end_matches("आदि")
                .trim()
                .trim_end_matches('।')
                .trim();
            if t.is_empty() || !is_devanagari_token(t) {
                return None;
            }
            Some(t.to_string())
        })
        .collect()
}

fn notice_examples_for_hrasva_dirgha() -> Vec<String> {
    let raw = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/Notices-pages-77-99.md"
    ))
    .expect("read docs/Notices-pages-77-99.md");
    let plain = raw.replace("**", "");

    let mut examples = Vec::new();
    for line in plain.lines().map(str::trim) {
        if !line.contains(':') {
            continue;
        }
        let has_claim = line.contains("ह्रस्व हुन्छ") || line.contains("दीर्घ हुन्छ");
        if !has_claim {
            continue;
        }
        let Some((lhs, rhs)) = line.split_once(':') else {
            continue;
        };
        let lhs = lhs.trim();
        let rhs = rhs.trim();
        let scoped = lhs.contains("सुरुमा") || lhs.contains("बिचमा") || lhs.contains("अन्त्यमा");
        if !scoped {
            continue;
        }
        examples.extend(parse_examples(rhs));
    }
    examples
}

#[test]
fn notices_examples_alignment_guard() {
    let mut actual = BTreeSet::new();

    for example in notice_examples_for_hrasva_dirgha() {
        let p = derive(&example);
        if !p.is_correct && p.output != example {
            actual.insert(example);
        }
    }

    let expected: BTreeSet<String> = KNOWN_NOTICE_EXAMPLE_CONTRADICTIONS
        .iter()
        .map(|s| (*s).to_string())
        .collect();

    assert_eq!(
        actual, expected,
        "Notice/example alignment drift detected.\nUpdate rules/correction-table, then adjust KNOWN_NOTICE_EXAMPLE_CONTRADICTIONS intentionally."
    );
}

fn assert_clean_samples(subsection: &str, words: &[&str]) {
    for &word in words {
        let p = derive(word);
        assert!(
            p.is_correct && p.output == word,
            "{subsection}: expected valid Notice sample {word:?} to stay accepted, got {:?} ({:?})",
            p.output,
            p.steps
        );
    }
}

fn assert_rewritten_samples(subsection: &str, cases: &[(&str, &str)]) {
    for &(incorrect, expected) in cases {
        let p = derive(incorrect);
        assert!(
            !p.is_correct && p.output == expected,
            "{subsection}: expected {incorrect:?} -> {expected:?}, got {:?} ({:?})",
            p.output,
            p.steps
        );
    }
}

fn assert_rewritten_with_code(subsection: &str, cases: &[(&str, &str, &str)]) {
    for &(incorrect, expected, code_fragment) in cases {
        let p = derive(incorrect);
        assert_eq!(
            p.output, expected,
            "{subsection}: wrong output for {incorrect:?}: {:?}",
            p.steps
        );
        assert!(
            !p.is_correct
                && p.steps
                    .iter()
                    .any(|step| step.rule.code().contains(code_fragment)),
            "{subsection}: expected rule code containing {code_fragment:?} for {incorrect:?}, got {:?}",
            p.steps
        );
    }
}

#[test]
fn subsection_sampling_3ka_a_initial_hrasva() {
    // Notices 3(क)(अ)-1..13 positive accepted samples across every numbered subrule.
    assert_clean_samples(
        "3(क)(अ)-1..13",
        &[
            "निश्चल",  // 1: उपसर्ग
            "द्वितीय", // 2: द्वि/त्रि
            "किसान",  // 3: अव्युत्पन्न नाम
            "किताब",  // 4: आगन्तुक नाम
            "तिमी",   // 5: सर्वनाम
            "चिल्लो",  // 6: विशेषण
            "दुई",     // 7: सङ्ख्यावाचक (तीन अपवाद तल)
            "किन्",    // 8: धातु
            "दिन्छ",   // 9: क्रियापद
            "हिजो",   // 10: अव्यय
            "किटिक्क", // 11: अनुकरणात्मक
            "दुध",     // 12: तद्भव (दुग्ध -> दुध)
            "पुर्बेली",  // 13: तत्सम + नेपाली प्रत्यय
        ],
    );

    // 3(क)(अ)-12 homograph preservation note: both meanings stay accepted without context.
    assert_clean_samples(
        "3(क)(अ)-12-homographs",
        &["फूल", "फुल", "तीन", "तिन", "जून", "जुन"],
    );

    // Misspelled probes sampled per numbered 3(क)(अ) subrule.
    assert_rewritten_with_code(
        "3(क)(अ)-1..13-probes",
        &[
            ("सूमार्ग", "सुमार्ग", "3(क)(अ)-1"),
            ("द्वीतीय", "द्वितीय", "3(क)(अ)-2"),
            ("कीसान", "किसान", "3(क)(अ)-3"),
            ("कीताब", "किताब", "3(क)(अ)-4"),
            ("तीमी", "तिमी", "3(क)(अ)-5"),
            ("चील्लो", "चिल्लो", "3(क)(अ)-6"),
            ("ऊन्नाइस", "उन्नाइस", "3(क)(अ)-7"),
            ("कीन्", "किन्", "3(क)(अ)-8"),
            ("दीन्छ", "दिन्छ", "3(क)(अ)-9"),
            ("हीजो", "हिजो", "3(क)(अ)-10"),
            ("कीटिक्क", "किटिक्क", "3(क)(अ)-11"),
            ("बूढो", "बुढो", "3(क)(अ)"),
            ("स्वीकार्नु", "स्विकार्नु", "3(क)(अ)-13"),
        ],
    );
}

#[test]
fn subsection_sampling_3ka_aa_medial_hrasva() {
    // Notices 3(क)(आ)-1..10 positive accepted samples across every numbered subrule.
    assert_clean_samples(
        "3(क)(आ)-1..10",
        &[
            "अनुभव",   // 1: उपसर्ग मध्य
            "दैनिक",   // 2: इक/इका/इत/... प्रत्यय
            "सम्धिनी", // 3: व्युत्पन्न नाम
            "बहिनी",  // 4: अव्युत्पन्न नाम
            "तसबिर",  // 5: आगन्तुक (also तस्बिर)
            "हरियो",  // 6: विशेषण
            "पढुन्",    // 7: क्रियापद मध्य
            "गरिन्छ",  // 8: कर्म/भाव वाच्य
            "सामुन्ने",  // 9: अव्यय
            "जुरुक्क",   // 10: अनुकरणात्मक
        ],
    );

    assert_rewritten_with_code(
        "3(क)(आ)-1..10-probes",
        &[
            ("अनूभव", "अनुभव", "3(क)(आ)-1"),
            ("दैनीक", "दैनिक", "3(क)(आ)-2"),
            ("भरीया", "भरिया", "3(क)(आ)"),
            ("कुकूर", "कुकुर", "3(क)(आ)-4"),
            ("मजदूर", "मजदुर", "3(क)(आ)-5"),
            ("पोसीलो", "पोसिलो", "3(क)(आ)-6"),
            ("पढून्", "पढुन्", "3(क)(आ)-7"),
            ("गरीन्छ", "गरिन्छ", "3(क)(आ)-8"),
            ("सालीन्दा", "सालिन्दा", "3(क)(आ)-9"),
            ("जुरूक्क", "जुरुक्क", "3(क)(आ)-10"),
        ],
    );
}

#[test]
fn subsection_sampling_3ka_i_final_hrasva() {
    // Notices 3(क)(इ)-1..9 positive accepted samples across every numbered subrule.
    assert_clean_samples(
        "3(क)(इ)-1..9",
        &[
            "दाजु",   // 1: पुलिङ्गी नाम (अपवाद: खसी/सम्धी/हात्ती/स्वामी)
            "गाउँ",   // 2: स्थानवाचक/निर्जीव नाम
            "बसाइँ",  // 3: आइ/आइँ/याइ/याइँ/आउ/नु प्रत्यय
            "सिकारु", // 4: आरु/आलु/उ/एलु/तु विशेषण
            "अगाडि", // 5: मूल अव्यय
            "देखि",   // 6: विभक्ति (लाई/की/री/नी बाहेक)
            "त्यति",  // 7: ति अव्यय
            "गर्छु",   // 8: नु/छु क्रियापद
            "गति",   // 9: ति/धि/नि/टि/पि अन्त्य
        ],
    );

    // Exceptions and bare contextual forms stay accepted.
    assert_clean_samples(
        "3(क)(इ)-exceptions",
        &["हात्ती", "मलाई", "पढ्नू", "देखी", "लागी"],
    );

    assert_rewritten_with_code(
        "3(क)(इ)-1..9-probes",
        &[
            ("दाजू", "दाजु", "3(क)(इ)-1"),
            ("आलू", "आलु", "3(क)(इ)-2"),
            ("गराई", "गराइ", "3(क)(इ)-3"),
            ("मुख्याई", "मुख्याइँ", "3(क)(इ)-3"),
            ("सिकारू", "सिकारु", "3(क)(इ)-4"),
            ("अगाडी", "अगाडि", "3(क)(इ)-5"),
            ("घरदेखी", "घरदेखि", "3(क)(इ)-6"),
            ("निम्ती", "निम्ति", "3(क)(इ)-6"),
            ("त्यती", "त्यति", "3(क)(इ)-7"),
            ("पढ्छू", "पढ्छु", "3(क)(इ)-8"),
            ("पढ्नूपर्छ", "पढ्नुपर्छ", "3(क)(इ)-8"),
            ("गती", "गति", "3(क)(इ)-9"),
        ],
    );
}

#[test]
fn subsection_sampling_3ka_ii_and_u_dirgha() {
    // Notices 3(क)(ई)-1..2 & 3(क)(उ)-1..2.
    assert_clean_samples("3(क)(ई),(उ)", &["जीवन", "सूक्त", "केन्द्रीय", "एकीकरण"]);

    assert_rewritten_with_code(
        "3(क)(ई),(उ)-probes",
        &[
            ("भुमि", "भूमि", "3(क)(ई)-1"),
            ("सुसुचित", "सुसूचित", "3(क)(ई)-1"),
            ("सुक्ति", "सूक्ति", "3(क)(ई)-2"),
            ("पुर्वीय", "पूर्वीय", "3(क)(उ)-1"),
            ("एकिकरण", "एकीकरण", "3(क)(उ)-2"),
        ],
    );
}

#[test]
fn subsection_sampling_3ka_uu_final_dirgha() {
    // Notices 3(क)(ऊ)-1..16 positive accepted samples across all 16 subsections.
    assert_clean_samples(
        "3(क)(ऊ)-1..16",
        &[
            "ज्ञानी",    // 1: ई प्रत्यय
            "रूपवती",    // 2: वती/वी प्रत्यय
            "दिदी",     // 3: स्त्रीलिङ्गी नाम
            "गोरी",     // 4: स्त्रीलिङ्गी विशेषण
            "व्यापारी",  // 5: पेसा/जाति/थर
            "फर्सी",     // 6: ईकारान्त निर्जीव नाम
            "तिनी",     // 7: सर्वनाम
            "धनी",      // 8: ईकारान्त विशेषण
            "साठी",     // 9: सङ्ख्यावाचक
            "लेख्नू",      // 10: विध्यर्थक/स्त्रीलिङ्गी क्रियापद (पढ्नू, गरी)
            "नेपाली",    // 11: स्थान/नदी/भाषा
            "कोही",     // 12: ही अव्यय
            "यसरी",     // 13: अरी/तरी अव्यय
            "गरी",      // 14: एर अर्थक असमापक
            "इमानदारी", // 15: भाववाची नाम
            "रामजी",    // 16: मानबोधक/आदरसूचक
        ],
    );

    // Implemented correction probes (4 & 6 via reviewed semantic inventory; 10 remains context-blocked).
    assert_rewritten_samples(
        "3(क)(ऊ)-probes",
        &[
            ("योगि", "योगी"),   // 1
            ("रूपवति", "रूपवती"), // 2
            ("भाउजु", "भाउजू"),   // 3
            ("चुच्चि", "चुच्ची"),   // 4 (reviewed inventory)
            ("फर्सि", "फर्सी"),   // 6 (reviewed inventory)
            ("तिनि", "तिनी"),   // 7
            ("धनि", "धनी"),     // 8
            ("मेचि", "मेची"),     // 11
            ("कोहि", "कोही"),   // 12
            ("गुरूज्यू", "गुरुज्यू"),   // 16 / initial hrasva
        ],
    );
}

#[test]
fn subsection_sampling_3kha_nasals() {
    // Notices 3(ख)(अ)-1..3 (shirbindu + all 5 panchham vargas + tadbhav) and 3(ख)(आ)-1..4 (chandrabindu).
    assert_clean_samples(
        "3(ख)(अ),(आ)",
        &[
            "संयोग",   // 3(ख)(अ)-1: य/र/ल/व/श/ष/स/ह/ज्ञ अघि शिरविन्दु
            "अङ्क",    // 3(ख)(अ)-2: कवर्ग -> ङ्
            "सञ्चालन", // 3(ख)(अ)-2: चवर्ग -> ञ्
            "दण्ड",    // 3(ख)(अ)-2: टवर्ग -> ण्
            "सन्देश",   // 3(ख)(अ)-2: तवर्ग -> न्
            "सम्पूर्ण",  // 3(ख)(अ)-2: पवर्ग -> म्
            "झन्डा",   // 3(ख)(अ)-3: तद्भव/आगन्तुक पञ्चम अपवाद
            "अँगार",   // 3(ख)(आ)-1: तद्भव/आगन्तुक चन्द्रबिन्दु
            "खाएँ",    // 3(ख)(आ)-2: प्रथम पुरुष क्रियापद
            "आउँदा",   // 3(ख)(आ)-3: दा/दै प्रत्यय
            "आउँछ",    // 3(ख)(आ)-4: द्विस्वरान्त + छ/थ
        ],
    );

    assert_rewritten_samples(
        "3(ख)-probes",
        &[
            ("सँवाद", "संवाद"),    // 3(ख)(आ)-1
            ("अंक", "अङ्क"),       // 3(ख)(अ)-2 कवर्ग
            ("संचालन", "सञ्चालन"), // 3(ख)(अ)-2 चवर्ग
            ("दंड", "दण्ड"),       // 3(ख)(अ)-2 टवर्ग
            ("संदेश", "सन्देश"),     // 3(ख)(अ)-2 तवर्ग
            ("संपूर्ण", "सम्पूर्ण"),   // 3(ख)(अ)-2 पवर्ग
            ("झण्डा", "झन्डा"),    // 3(ख)(अ)-3
            ("जान्छौं", "जान्छौँ"),  // 3(ख)(आ)-2
            ("आउंदा", "आउँदा"),    // 3(ख)(आ)-3
            ("आउंछ", "आउँछ"),      // 3(ख)(आ)-4
        ],
    );
}

#[test]
fn subsection_sampling_3ga_similar_sounds() {
    // Notices 3(ग)(अ)..(ऊ) accepted forms across sibilant, ba/va, ya/e, ri/kri, ksha/chhya, gya/gyaa.
    assert_clean_samples(
        "3(ग)(अ)..(ऊ)",
        &[
            "शशी",    // (अ) श
            "कष्ट",    // (अ) ष
            "सहिद",   // (अ) स (आगन्तुक)
            "बुद्धि",   // (आ) ब
            "विकास",  // (आ) व
            "ओठ",     // (आ) ओ
            "गएर",    // (इ) ए
            "यथार्थ",  // (इ) य
            "ऋषि",    // (ई) ऋ
            "रिबन",   // (ई) रि
            "क्षति",   // (उ) क्ष
            "ओछ्यान",  // (उ) छ्य
            "विज्ञान", // (ऊ) ज्ञ
            "ग्याँस",   // (ऊ) ग्याँ
            "ग्यारेज",  // (ऊ) ग्या
        ],
    );

    assert_rewritten_samples(
        "3(ग)-probes",
        &[
            ("सासन", "शासन"),     // (अ) श
            ("सेष", "शेष"),         // (अ) ष
            ("शहीद", "सहिद"),     // (अ) स
            ("प्रसाशन", "प्रशासन"), // (अ) श/स
            ("बिकास", "विकास"),   // (आ) व
            ("गयेर", "गएर"),       // (इ) ए
            ("एथार्थ", "यथार्थ"),   // (इ) य
            ("रिषि", "ऋषि"),      // (ई) ऋ
            ("लछ्य", "लक्ष्य"),      // (उ) क्ष
            ("बिज्ञान", "विज्ञान"), // (ऊ)/(आ) ब->व/ज्ञ
        ],
    );
}

#[test]
fn subsection_sampling_3nga_halanta_ajanta() {
    // Notices 3(ङ) halanta 1..4 & ajanta 1..8 positive accepted samples.
    assert_clean_samples(
        "3(ङ)-halanta-ajanta",
        &[
            "पढ्",      // हलन्त 1: व्यञ्जनान्त धातु
            "गइस्",     // हलन्त 2: द्वितीय पुरुष अनादर
            "जान्छन्",   // हलन्त 3: तृतीय पुरुष बहुवचन/आदरार्थी
            "बुद्धिमान्", // हलन्त 4: मान्/वान्/वत्
            "म",       // अजन्त 1: एकाक्षरी सर्वनाम/अव्यय
            "बाहिर",   // अजन्त 2: स्वरान्त अव्यय
            "पढ",      // अजन्त 3: सामान्य आदरार्थी आज्ञार्थ
            "भनेन",     // अजन्त 4: न-अकरण
            "गर्छ",     // अजन्त 5: छ-समापक
            "हेर्न",     // अजन्त 6: असमापक
            "टिलिक्क",  // अजन्त 7: अनुकरणात्मक
            "हिमाल",   // अजन्त 8: नाम/सर्वनाम/विशेषण
        ],
    );

    // Context-ambiguous root/imperative pairs remain accepted in token-level derive().
    assert_clean_samples("3(ङ)-ambiguous-pairs", &["हेर", "हेर्"]);

    assert_rewritten_samples(
        "3(ङ)-probes",
        &[
            ("गइस", "गइस्"),       // हलन्त 2
            ("सुन्छन", "सुन्छन्"),     // हलन्त 3
            ("गुणवान", "गुणवान्"),   // हलन्त 4
            ("र्", "र"),           // अजन्त 1
            ("बाहिर्", "बाहिर"),   // अजन्त 2
            ("गर्दैन्", "गर्दैन"),     // अजन्त 4
            ("हेर्न्", "हेर्न"),       // अजन्त 6
            ("टिलिक्क्", "टिलिक्क"), // अजन्त 7
            ("कठोर्", "कठोर"),     // अजन्त 8
            ("कोट्", "कोट"),       // PS-Saisanik 3(ग) आगन्तुक अजन्त
        ],
    );
}
