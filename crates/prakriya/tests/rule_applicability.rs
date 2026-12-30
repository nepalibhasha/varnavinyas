use varnavinyas_prakriya::{
    DiagnosticKind, RuleCategory, collect_rule_hits, derive, final_u_nominal_reading,
    is_supported_uu_command, rule_competing_spelling,
};

#[test]
fn lexical_categories_are_not_inferred_from_another_words_ending() {
    for word in ["कि", "पछि", "गजानन", "प्रजनन", "अधिप्रजनन", "कालीन"]
    {
        assert!(
            collect_rule_hits(word).is_empty(),
            "{word}: {:?}",
            collect_rule_hits(word)
        );
    }
}

#[test]
fn supported_verb_and_suffix_rules_keep_their_specific_reasons() {
    for (input, output, citation) in [
        ("गरि", "गरी", "3(क)(ऊ)-14"),
        ("जान्छन", "जान्छन्", "3(ङ)-3"),
        ("गर्दैनन", "गर्दैनन्", "3(ङ)-3"),
        ("योगि", "योगी", "3(क)(ऊ)-1"),
        ("कमीटी", "कमिटी", "3(क)(आ)-5"),
    ] {
        let p = derive(input);
        assert_eq!(p.output, output, "{input}");
        assert_eq!(p.steps[0].rule.code(), citation, "{input}");
    }
}

#[test]
fn generic_ba_va_does_not_reverse_reviewed_forms_or_damage_inflections() {
    for word in [
        "बनेको",
        "आवाजमा",
        "जिम्मेवारीको",
        "आइतबारमा",
        "बुधबार",
        "बिनाविभागीय",
    ] {
        assert_eq!(derive(word).output, word);
    }
    for (input, expected) in [
        ("बिकास", "विकास"),
        ("विन्दु", "बिन्दु"),
        ("बुधवार", "बुधबार"),
        ("विनाविभागीय", "बिनाविभागीय"),
    ] {
        let output = derive(input).output;
        assert_eq!(output, expected);
        assert_eq!(
            derive(&output).output,
            output,
            "correction must remain stable: {input}"
        );
    }
}

#[test]
fn accepted_forms_explain_their_specific_spelling_without_a_correction() {
    for (word, code) in [("भाउजू", "3(क)(ऊ)-3"), ("जाऊ", "3(क)(ऊ)-10")] {
        let analysis = varnavinyas_prakriya::analyze(word);
        assert!(analysis.is_correct, "{analysis:?}");
        assert!(analysis.correction.is_none());
        assert_eq!(analysis.rule_notes[0].rule.code(), code);
        assert!(
            !analysis
                .rule_notes
                .iter()
                .any(|note| note.explanation.contains("ह्रस्व नियम लागू"))
        );
    }
    let unrelated = varnavinyas_prakriya::analyze("आवाज");
    assert!(
        !unrelated
            .rule_notes
            .iter()
            .any(|note| matches!(note.rule.code(), "3(क)(ऊ)-3" | "3(क)(ऊ)-10"))
    );
}

#[test]
fn root_and_imperative_spellings_do_not_correct_each_other() {
    for stem in [
        "हेर",
        "पढ",
        "भन",
        "उठ",
        "डुल",
        "हिँड",
        "देख",
        "गर",
        "बुझ",
        "लुक",
        "लेख",
    ] {
        for word in [stem.to_string(), format!("{stem}्")] {
            assert!(
                collect_rule_hits(&word).is_empty(),
                "{word}: {:?}",
                collect_rule_hits(&word)
            );
            assert_eq!(derive(&derive(&word).output).output, word);
            let a = varnavinyas_prakriya::analyze(&word);
            assert!(
                a.rule_notes
                    .iter()
                    .any(|n| n.rule.code() == "3(ङ)-1, 3(ङ)-अजन्त-3")
            );
        }
    }
    assert_eq!(derive("जान्छन").output, "जान्छन्");
    assert_eq!(derive("बाहिर्").output, "बाहिर");
}

#[test]
fn unknown_or_inferred_origin_does_not_generate_etymological_facts() {
    for word in ["कखगघङ", "नेपाले"] {
        let a = varnavinyas_prakriya::analyze(word);
        assert!(a.rule_notes.is_empty(), "{word}: {:?}", a.rule_notes);
        let api = varnavinyas_prakriya::ApiWordAnalysis::from(a);
        assert_eq!(api.origin, "unknown");
        assert_eq!(api.origin_source, "unknown");
        assert_eq!(api.origin_confidence, 0.0);
    }
    let documented = varnavinyas_prakriya::analyze("अध्ययन");
    assert!(!documented.rule_notes.is_empty());
}

#[test]
fn pronoun_alternates_require_independent_grammatical_evidence() {
    for input in ["तीमी", "तीनी", "यीनी", "ऊनी"] {
        assert_eq!(derive(input).steps[0].rule.code(), "3(क)(अ)-5", "{input}");
        assert!(
            collect_rule_hits(input)
                .iter()
                .all(|hit| hit.prakriya.steps[0].rule.code() != "3(क)(अ)-3")
        );
    }
    for (input, output, codes) in [
        ("हामि", "हामी", &["3(क)(ऊ)-7"][..]),
        ("तिमि", "तिमी", &["3(क)(ऊ)-7"][..]),
        ("यिनि", "यिनी", &["3(क)(ऊ)-7"][..]),
        // The headword explicitly documents तिन+ई, so keep this alternate.
        ("तिनि", "तिनी", &["3(क)(ऊ)-7", "3(क)(ऊ)-1"][..]),
        // उनी also has an adjective sense in the lexicon.
        ("उनि", "उनी", &["3(क)(ऊ)-7", "3(क)(ऊ)-8"][..]),
    ] {
        let hits = collect_rule_hits(input);
        assert_eq!(derive(input).output, output);
        let actual: Vec<_> = hits
            .iter()
            .map(|h| h.prakriya.steps[0].rule.code())
            .collect();
        assert_eq!(actual, codes, "{input}: {hits:?}");
    }
    for input in ["योगि", "त्यागि", "ज्ञानि", "घाति", "द्रोहि"]
    {
        assert!(
            collect_rule_hits(input).iter().any(|hit| hit
                .prakriya
                .steps
                .iter()
                .any(|step| step.rule.code() == "3(क)(ऊ)-1")),
            "{input}"
        );
    }
    assert_eq!(
        varnavinyas_prakriya::analyze("हामी").rule_notes[0]
            .rule
            .code(),
        "3(क)(ऊ)-7"
    );
    let adjective = collect_rule_hits("भौतीक");
    assert!(
        adjective.len() > 1,
        "distinct supported reasons must remain"
    );
    let suffix_noun_hits: Vec<_> = collect_rule_hits("गायीका")
        .into_iter()
        .map(|h| h.prakriya.steps[0].rule.code())
        .collect();
    assert_eq!(
        suffix_noun_hits,
        vec!["3(क)(आ)-2"],
        "medial suffix-family nouns should stay on 3(क)(आ)-2 without redundant 3(क)(आ)-3/4 alternates"
    );
    assert_eq!(derive("परीचारिका").output, "परिचारिका");
    assert_eq!(derive("अनूक्रमणिका").output, "अनुक्रमणिका");
}

#[test]
fn migrated_section3_forms_derive_via_pattern_rules_not_correction_table() {
    let cases = [
        ("व्यवहारिक", "व्यावहारिक", "3(क)"),
        ("दैनीकी", "दैनिकी", "3(क)(आ)-3"),
        ("अनुभूती", "अनुभूति", "3(क)(इ)-9"),
        ("खुर्सानि", "खुर्सानी", "3(क)(ऊ)-3"),
        ("पहाडि", "पहाडी", "3(क)(ऊ)-8"),
        ("भनि", "भनी", "3(क)(ऊ)-14"),
        ("स्वीकार्नु", "स्विकार्नु", "3(क)(अ)-13"),
        ("पूर्वेली", "पुर्वेली", "3(क)(अ)-13"),
        ("पुर्वी", "पूर्वी", "3(क)(उ)-1"),
        ("पुर्वीय", "पूर्वीय", "3(क)(उ)-1"),
        ("सिँह", "सिंह", "3(ख)(आ)-1"),
        ("सँवाद", "संवाद", "3(ख)(आ)-1"),
        ("सासन", "शासन", "3(ग)(अ)-तत्सम-lex"),
        ("सेष", "शेष", "3(ग)(अ)-तत्सम-lex"),
        ("एशिया", "एसिया", "3(ग)(अ)-9"),
        ("रिषि", "ऋषि", "3(ग)(ई)-ऋ-1"),
        ("रितु", "ऋतु", "3(ग)(ई)-ऋ-1"),
        ("क्रिति", "कृति", "3(ग)(ई)-ऋ-1"),
        ("रिषिमुनि", "ऋषिमुनि", "3(ग)(ई)-ऋ-1"),
        ("एथार्थ", "यथार्थ", "3(ग)(इ)-य-4"),
        ("यकता", "एकता", "3(ग)(इ)-ए-5"),
        ("लछ्य", "लक्ष्य", "3(ग)(उ)-क्ष-1"),
        ("इक्षा", "इच्छा", "3(ग)(उ)-छ्य-3"),
    ];

    for (input, expected, expected_code) in cases {
        assert!(
            !varnavinyas_prakriya::is_in_correction_table(input),
            "{input} should flow through pattern rules instead of correction_table"
        );
        let p = derive(input);
        assert_eq!(p.output, expected, "{input}");
        assert_eq!(
            p.steps[0].rule.code(),
            expected_code,
            "{input}: {:?}",
            p.steps
        );
    }

    // Valid lexicon words ending in -ेली or -नु must not trigger suffix-hrasva rules.
    for valid in ["सुदूरपश्चिमेली", "फुपूचेली", "पानीसिस्नु", "पुतलीफर्काउनु"]
    {
        assert_eq!(
            derive(valid).output,
            valid,
            "valid lexicon word {valid} should not be rewritten"
        );
    }

    // Derived -एली forms must not emit a spurious 3(क)(अ)-3 underived-noun alternate.
    let purveli_codes: Vec<_> = collect_rule_hits("पूर्वेली")
        .into_iter()
        .map(|h| h.prakriya.steps[0].rule.code())
        .collect();
    assert_eq!(purveli_codes, vec!["3(क)(अ)-13"]);
}

#[test]
fn dictionary_commands_in_uu_are_never_hard_errors() {
    // Issue #11: 592 of these were rewritten to a short उ.
    let headwords = include_str!("../../../data/headwords.tsv");
    let mut checked = 0;
    for line in headwords.lines().skip(1) {
        let Some((word, pos)) = line.split_once('\t') else {
            continue;
        };
        if !varnavinyas_kosha::part_of_speech::is_verb(pos) || word.contains(char::is_whitespace) {
            continue;
        }
        let Some(stem) = word.strip_suffix("ाउनु") else {
            continue;
        };
        for command in [format!("{stem}ाऊ"), format!("न{stem}ाऊ")] {
            let prakriya = derive(&command);
            assert!(
                prakriya.is_correct || prakriya.kind == DiagnosticKind::Ambiguous,
                "{command} is a command form of {word}: {prakriya:?}"
            );
        }
        checked += 1;
    }
    assert!(checked > 2_500, "only {checked} commands were checked");
}

#[test]
fn command_evidence_needs_a_vowel_stem_and_a_dictionary_verb() {
    for command in [
        "खाऊ",
        "जाऊ",
        "गाऊ",
        "देखाऊ",
        "आऊ",
        "पिऊ",
        "जिऊ",
        "नखाऊ",
        "नआऊ",
        "नदेखाऊ",
        "नपिऊ",
    ] {
        assert!(is_supported_uu_command(command), "{command}");
    }
    for other in [
        // A consonant stem never takes an independent ऊ.
        "पढऊ",
        "गरऊ",
        "खेलऊ",
        "देखऊ",
        "बचऊ",
        "बोलऊ",
        "नपढऊ",
        // The command vowel differs from the infinitive: धोऊ, देऊ.
        "धुऊ",
        "दिऊ",
        // गुनुगुनु is an adverb (क्रियाविशेषण), not a verb.
        "गुनुगुऊ",
        "घाऊ",
        "ऊ",
        "नऊ",
        "",
        "मन खाऊ",
        "खाऊ ",
    ] {
        assert!(!is_supported_uu_command(other), "{other:?}");
    }
}

#[test]
fn command_winners_are_stable_and_not_duplicated() {
    for (word, output) in [
        ("टिकाऊ", Some("टिकाउ")),
        ("खाउ", Some("खाऊ")),
        ("देखाऊ", None),
    ] {
        let winner = derive(word);
        let hits = collect_rule_hits(word);
        let outputs: Vec<_> = hits.iter().map(|h| h.prakriya.output.as_str()).collect();
        assert_eq!(outputs, output.into_iter().collect::<Vec<_>>(), "{word}");
        match hits.first() {
            Some(hit) => {
                assert_eq!(hit.spec_id, Some("hd-final-u-command"), "{word}");
                assert_eq!(winner.output, hit.prakriya.output);
                assert_eq!(winner.kind, DiagnosticKind::Ambiguous);
                assert_eq!(winner.kind, hit.kind);
                assert_eq!(winner.category, Some(hit.category));
                assert_eq!(winner.steps.len(), hit.prakriya.steps.len());
            }
            None => assert!(winner.is_correct, "{word}: {winner:?}"),
        }
    }
}

#[test]
fn nominal_reading_carries_its_own_metadata() {
    let reading = final_u_nominal_reading("टिकाऊ").expect("टिकाउ");
    assert_eq!(reading.output, "टिकाउ");
    assert_eq!(reading.category, Some(RuleCategory::HrasvaDirgha));
    assert_eq!(reading.kind, DiagnosticKind::Ambiguous);
    // No verb घाउनु exists, so घाऊ is not a competing command.
    assert!(final_u_nominal_reading("घाऊ").is_none());
}

const COMPETING: &str = "ortho-competing-spelling";

#[test]
fn competing_spelling_winners_are_stable() {
    for (word, output, kind, heuristic_wins) in [
        ("पछी", "पछि", DiagnosticKind::Ambiguous, true),
        ("गनेश", "गणेश", DiagnosticKind::Ambiguous, true),
        ("ईच्छा", "इच्छा", DiagnosticKind::Error, false),
        ("शीर", "शिर", DiagnosticKind::Error, false),
        ("शान्ती", "शान्ति", DiagnosticKind::Error, false),
        ("शितल", "शीतल", DiagnosticKind::Error, false),
        ("दिक्षा", "दीक्षा", DiagnosticKind::Error, false),
        ("सुक्ष्म", "सूक्ष्म", DiagnosticKind::Error, false),
    ] {
        let winner = derive(word);
        assert_eq!(winner.output, output, "{word}");
        assert_eq!(winner.kind, kind, "{word}");

        let hits = collect_rule_hits(word);
        assert_eq!(hits[0].prakriya.output, output, "{word}");
        assert_eq!(hits[0].kind, kind, "{word}");
        assert_eq!(hits[0].spec_id == Some(COMPETING), heuristic_wins, "{word}");
        // The heuristic appears only where it says something new.
        assert_eq!(
            hits.iter().any(|hit| hit.spec_id == Some(COMPETING)),
            heuristic_wins,
            "{word}: {hits:?}"
        );
    }
}

#[test]
fn derive_and_collected_hits_agree_on_one_vowel_misspellings() {
    let headwords = include_str!("../../../data/headwords.tsv");
    let mut checked = 0;
    for word in headwords
        .lines()
        .skip(1)
        .filter_map(|line| line.split('\t').next())
        .filter(|word| word.contains(['श', 'ष', 'छ']) && !word.contains(' '))
        .step_by(8)
    {
        for (from, to) in [('ि', "ी"), ('ी', "ि"), ('ु', "ू"), ('ू', "ु"), ('ण', "न")]
        {
            if !word.contains(from) {
                continue;
            }
            let misspelled = word.replacen(from, to, 1);
            let winner = derive(&misspelled);
            let hits = collect_rule_hits(&misspelled);
            match hits.first() {
                Some(hit) => {
                    assert_eq!(winner.output, hit.prakriya.output, "{misspelled}");
                    assert_eq!(winner.kind, hit.kind, "{misspelled}");
                }
                None => assert!(winner.is_correct, "{misspelled}"),
            }
            for (i, hit) in hits.iter().enumerate() {
                assert!(
                    hit.spec_id != Some(COMPETING)
                        || !hits[..i].iter().any(|earlier| {
                            earlier.kind == DiagnosticKind::Error
                                && earlier.prakriya.output == hit.prakriya.output
                        }),
                    "{misspelled} repeats an error: {hits:?}"
                );
            }
            checked += 1;
        }
    }
    assert!(checked > 1_000, "only {checked} misspellings were checked");
}

#[test]
fn competing_spelling_helper_is_non_blocking_when_called_directly() {
    let hit = rule_competing_spelling("पछी").expect("पछि");
    assert_eq!(hit.kind, DiagnosticKind::Ambiguous);
    assert_eq!(hit.category, Some(RuleCategory::ShuddhaTable));
    for word in ["छ", "छन्", "छैन", "हुन्छ", "गर्छ", "देश", "इक्षा", "पक्षी"]
    {
        assert!(rule_competing_spelling(word).is_none(), "{word}");
    }
}
