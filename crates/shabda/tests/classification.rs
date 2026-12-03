use varnavinyas_shabda::{
    AffixKind, Origin, OriginSource, analyze_affixes, best_analysis, best_root, classify,
    classify_with_provenance, decompose, has_known_root, has_supported_analysis,
    lookup_root_candidates, tables,
};

// S1: Classifies विज्ञान as Tatsam
#[test]
fn s1_classify_tatsam_vigyaan() {
    assert_eq!(classify("विज्ञान"), Origin::Tatsam);
}

// S2: Classifies आगो as Tadbhav
#[test]
fn s2_classify_tadbhav_aago() {
    assert_eq!(classify("आगो"), Origin::Tadbhav);
}

// S3: Classifies टोपी as Deshaj
#[test]
fn s3_classify_deshaj_topi() {
    assert_eq!(classify("टोपी"), Origin::Deshaj);
}

// S4: Classifies कम्प्युटर as Aagantuk
#[test]
fn s4_classify_aagantuk_computer() {
    assert_eq!(classify("कम्प्युटर"), Origin::Aagantuk);
}

// S5: Decomposes प्रशासन
#[test]
fn s5_decompose_prashaasan() {
    let m = decompose("प्रशासन");
    assert_eq!(m.prefixes, vec!["प्र"]);
    assert_eq!(m.root, "शासन");
}

// S6: Decomposes उल्लिखित
#[test]
fn s6_decompose_ullikhit() {
    let m = decompose("उल्लिखित");
    assert_eq!(m.prefixes, vec!["उत्"]);
    assert_eq!(m.root, "लिखित");
}

// Additional classification tests
#[test]
fn classify_tatsam_words() {
    assert_eq!(classify("ऋषि"), Origin::Tatsam);
    assert_eq!(classify("शेष"), Origin::Tatsam);
    assert_eq!(classify("लक्ष्य"), Origin::Tatsam);
    assert_eq!(classify("कृति"), Origin::Tatsam);
    assert_eq!(classify("महत्त्व"), Origin::Tatsam);
}

#[test]
fn classify_tadbhav_words() {
    assert_eq!(classify("हात"), Origin::Tadbhav);
    assert_eq!(classify("मिठो"), Origin::Tadbhav);
    assert_eq!(classify("हामी"), Origin::Tadbhav);
    assert_eq!(classify("दिदी"), Origin::Tadbhav);
}

#[test]
fn classify_aagantuk_words() {
    assert_eq!(classify("रजिस्टर"), Origin::Aagantuk);
    assert_eq!(classify("इन्डिया"), Origin::Aagantuk);
    assert_eq!(classify("मुद्दा"), Origin::Aagantuk);
}

#[test]
fn classify_deshaj_words() {
    assert_eq!(classify("टोपी"), Origin::Deshaj);
    assert_eq!(classify("चुला"), Origin::Deshaj);
    assert_eq!(classify("भाका"), Origin::Deshaj);
}

#[test]
fn classify_adhyaro_family_as_non_tatsam() {
    let d = classify_with_provenance("अँध्यारोपन");
    assert_ne!(
        d.origin,
        Origin::Tatsam,
        "अँध्यारोपन should not be forced into tatsam classification by a broad ध्य heuristic"
    );
}

#[test]
fn classify_with_provenance_override_source() {
    let d = classify_with_provenance("विज्ञान");
    assert_eq!(d.origin, Origin::Tatsam);
    assert_eq!(d.source, OriginSource::Override);
    assert!((d.confidence - 1.0).abs() < f32::EPSILON);
}

#[test]
fn classify_with_provenance_heuristic_source() {
    // Intentionally unknown to force heuristic fallback.
    let d = classify_with_provenance("क़लम");
    assert_eq!(d.source, OriginSource::Heuristic);
    assert_eq!(d.origin, Origin::Aagantuk);
}

#[test]
fn classify_with_provenance_headword_without_origin_is_unknown() {
    // "नेपाले" is a known headword with non-origin bracket metadata.
    let d = classify_with_provenance("नेपाले");
    assert_eq!(d.source, OriginSource::Unknown);
    assert_eq!(d.confidence, 0.0);
}

#[test]
fn decompose_empty() {
    let m = decompose("");
    assert_eq!(m.root, "");
    assert!(m.prefixes.is_empty());
    assert!(m.suffixes.is_empty());
}

#[test]
fn decompose_simple_word() {
    let m = decompose("शासन");
    assert!(m.prefixes.is_empty());
    // Should not strip any prefix from शासन itself
    assert!(!m.root.is_empty());
}

// Regression: prefix + suffix should co-occur when root remains large enough
#[test]
fn decompose_prefix_and_suffix_together() {
    // सुन्दरता with prefix = no prefix, suffix = ता, root = सुन्दर
    let m = decompose("सुन्दरता");
    assert!(m.prefixes.is_empty());
    assert_eq!(m.suffixes, vec!["ता"]);
    assert_eq!(m.root, "सुन्दर");
}

// Regression: उल्लिखित must NOT over-decompose (root must stay "लिखित", not "लिख")
#[test]
fn decompose_ullikhit_no_over_decompose() {
    let m = decompose("उल्लिखित");
    assert_eq!(m.prefixes, vec!["उत्"]);
    // "लिखित" should NOT be further decomposed to "लिख" + suffix "ित"
    // because the root would be too short (3 chars)
    assert_eq!(m.root, "लिखित");
    assert!(m.suffixes.is_empty());
}

/// PREFIX_FORMS must be sorted by descending sandhi_form byte length.
#[test]
fn prefix_forms_sorted_descending_by_byte_length() {
    let forms = tables::PREFIX_FORMS;
    for window in forms.windows(2) {
        let a_len = window[0].1.len();
        let b_len = window[1].1.len();
        assert!(
            a_len >= b_len,
            "PREFIX_FORMS not sorted: {:?} ({}B) before {:?} ({}B)",
            window[0].1,
            a_len,
            window[1].1,
            b_len
        );
    }
}

/// SUFFIXES must be sorted by descending byte length.
#[test]
fn suffixes_sorted_descending_by_byte_length() {
    let suffixes = tables::SUFFIXES;
    for window in suffixes.windows(2) {
        let a_len = window[0].len();
        let b_len = window[1].len();
        assert!(
            a_len >= b_len,
            "SUFFIXES not sorted: {:?} ({}B) before {:?} ({}B)",
            window[0],
            a_len,
            window[1],
            b_len
        );
    }
}

#[test]
fn decompose_explicit_derivational_unjel() {
    let m = decompose("खाउन्जेल");
    assert!(m.suffixes.contains(&"उन्जेल".to_string()));
}

#[test]
fn decompose_explicit_derivational_at() {
    let m = decompose("सुरुआत");
    assert!(m.suffixes.contains(&"आत".to_string()) || m.suffixes.contains(&"अट".to_string()));
}

#[test]
fn decompose_nepali_to_nepal_plus_long_i() {
    let m = decompose("नेपाली");
    assert_eq!(m.root, "नेपाल");
    assert!(m.suffixes.contains(&"ई".to_string()));
}

#[test]
fn decompose_karunamaya_to_karuna_plus_maya() {
    let m = decompose("करुणामय");
    assert_eq!(m.root, "करुणा");
    assert!(m.suffixes.contains(&"मय".to_string()));
}

#[test]
fn root_candidates_include_known_suffix_root() {
    let candidates = lookup_root_candidates("नेपाली");
    assert!(candidates.iter().any(|candidate| {
        candidate.root == "नेपाल" && candidate.suffixes.iter().any(|suffix| suffix == "ई")
    }));
}

#[test]
fn best_root_prefers_known_decomposition() {
    let candidate = best_root("नेपाली").expect("नेपाली should produce a known root");
    assert_eq!(candidate.root, "नेपाल");
    assert!(candidate.suffixes.iter().any(|suffix| suffix == "ई"));
}

#[test]
fn has_known_root_false_for_gibberish() {
    assert!(!has_known_root("क्षत्र्यझ्फ"));
}

#[test]
fn supported_analysis_allows_prefix_plus_case_form() {
    assert!(has_supported_analysis("निराशाबाट"));
}

#[test]
fn supported_analysis_allows_particle_outside_case_marker() {
    assert!(has_supported_analysis("रामकोपनि"));
}

#[test]
fn supported_analysis_allows_stem_backed_by_attested_sibling() {
    assert!(has_supported_analysis("मच्छिन्द्रनाथको"));
}

#[test]
fn supported_analysis_rejects_gibberish_stack() {
    assert!(!has_supported_analysis("क्षत्र्यझ्फकोपनि"));
}

#[test]
fn best_analysis_keeps_prefix_in_surface_stem() {
    let analysis = best_analysis("प्रशासनमा").expect("prefix+case form should analyze");
    assert_eq!(analysis.stem, "प्रशासन");
    assert_eq!(analysis.root, "शासन");
    assert_eq!(analysis.prefixes, vec!["प्र"]);
    assert_eq!(analysis.prefix_segments.len(), 1);
    assert_eq!(analysis.prefix_segments[0].kind, AffixKind::Prefix);
    assert_eq!(analysis.suffixes, vec!["मा"]);
    assert_eq!(analysis.suffix_segments[0].kind, AffixKind::CaseMarker);
}

#[test]
fn best_analysis_collects_suffix_stack_in_surface_order() {
    let analysis = best_analysis("रामकोपनि").expect("stacked suffix form should analyze");
    assert_eq!(analysis.stem, "राम");
    assert_eq!(analysis.root, "राम");
    assert!(analysis.prefixes.is_empty());
    assert_eq!(analysis.suffixes, vec!["को", "पनि"]);
    assert_eq!(analysis.suffix_segments[0].kind, AffixKind::CaseMarker);
    assert_eq!(analysis.suffix_segments[1].kind, AffixKind::Particle);
}

#[test]
fn analyze_affixes_returns_structured_candidates() {
    let analyses = analyze_affixes("मच्छिन्द्रनाथको");
    assert!(analyses.iter().any(|analysis| {
        analysis.stem == "मच्छिन्द्रनाथ" && analysis.suffixes == vec!["को"]
    }));
}

#[test]
fn supported_analysis_allows_postposition_plus_particle_after_headword() {
    let analysis = best_analysis("रामसम्मपनि").expect("postposition+particle stack should analyze");
    assert_eq!(analysis.stem, "राम");
    assert_eq!(analysis.root, "राम");
    assert_eq!(analysis.suffixes, vec!["सम्म", "पनि"]);
    assert_eq!(analysis.suffix_segments[0].kind, AffixKind::Postposition);
    assert_eq!(analysis.suffix_segments[1].kind, AffixKind::Particle);
}

#[test]
fn supported_analysis_allows_case_variants_not_listed_in_words_file() {
    assert!(has_supported_analysis("रामसँगै"));
    assert!(has_supported_analysis("रामसँगको"));
    assert!(has_supported_analysis("रामनै"));
    assert!(has_supported_analysis("रामकै"));
    assert!(has_supported_analysis("प्रशासनसम्मपनि"));
}

#[test]
fn supported_analysis_allows_contracted_nai_after_n_stem() {
    let analysis = best_analysis("सुधार्नै").expect("contracted नै form should analyze");
    assert_eq!(analysis.stem, "सुधार्न");
    assert_eq!(analysis.root, "सुधार्न");
    assert_eq!(analysis.suffixes, vec!["नै"]);
    assert_eq!(analysis.suffix_segments[0].kind, AffixKind::Particle);
}

#[test]
fn supported_analysis_allows_shared_onset_particle_forms() {
    let (word, stem, suffix) = ("खलककै", "खलक", "कै");
    let analysis = best_analysis(word)
        .unwrap_or_else(|| panic!("shared-onset particle form {word} should analyze"));
    assert_eq!(analysis.stem, stem, "unexpected stem for {word}");
    assert_eq!(analysis.root, stem, "unexpected root for {word}");
    assert_eq!(
        analysis.suffixes,
        vec![suffix],
        "unexpected suffixes for {word}"
    );
    assert_eq!(
        analysis.suffix_segments[0].kind,
        AffixKind::Particle,
        "unexpected suffix kind for {word}"
    );
}

#[test]
fn supported_analysis_allows_shared_onset_case_marker_forms() {
    for (word, stem, suffix) in [
        ("अङ्कको", "अङ्क", "को"),
        ("अचम्ममा", "अचम्म", "मा"),
        ("अध्यापककी", "अध्यापक", "की"),
        ("अतीततिर", "अतीत", "तिर"),
        ("उससँग", "उस", "सँग"),
    ] {
        let analysis = best_analysis(word)
            .unwrap_or_else(|| panic!("shared-onset case form {word} should analyze"));
        assert_eq!(analysis.stem, stem, "unexpected stem for {word}");
        assert_eq!(
            analysis.suffixes,
            vec![suffix],
            "unexpected suffixes for {word}"
        );
    }
}

#[cfg(feature = "iterative-decompose")]
#[test]
fn decompose_allows_shared_onset_case_marker_forms() {
    for (word, root, suffix) in [
        ("अङ्कको", "अङ्क", "को"),
        ("अतीततिर", "अतीत", "तिर"),
        ("उससँग", "उस", "सँग"),
    ] {
        let m = decompose(word);
        assert_eq!(m.root, root, "unexpected root for {word}");
        assert_eq!(m.suffixes, vec![suffix], "unexpected suffixes for {word}");
    }
}

#[test]
fn classify_with_provenance_uses_shared_onset_case_marker_stem_lookup() {
    let d = classify_with_provenance("अध्यापककी");
    assert_eq!(d.source, OriginSource::Kosha);
    assert!(d.confidence >= 0.80);
}

#[cfg(feature = "iterative-decompose")]
#[test]
fn iterative_root_candidates_handle_case_suffixes() {
    let candidate = best_root("नेपालमा").expect("नेपालमा should resolve to नेपाल");
    assert_eq!(candidate.root, "नेपाल");
    assert_eq!(candidate.suffixes, vec!["मा"]);
}

#[cfg(feature = "iterative-decompose")]
#[test]
fn iterative_root_candidates_handle_plural_suffixes() {
    let candidate = best_root("घरहरु").expect("घरहरु should resolve to घर");
    assert_eq!(candidate.root, "घर");
    assert_eq!(candidate.suffixes, vec!["हरु"]);
}

#[test]
fn unknown_words_have_no_claimed_origin_evidence() {
    for word in ["", "कखगघङ", "नेपाले"] {
        let d = classify_with_provenance(word);
        assert_eq!(d.source, OriginSource::Unknown, "{word}: {d:?}");
        assert_eq!(d.confidence, 0.0);
    }
    assert!(classify_with_provenance("अध्ययन").source.is_documented());
    assert!(classify_with_provenance("भाउजू").source.is_documented());
    assert_eq!(
        classify_with_provenance("क़लम").source,
        OriginSource::Heuristic
    );
}

#[test]
fn prefix_stripping_needs_independent_root_evidence() {
    let lex = varnavinyas_kosha::kosha();
    assert!(!lex.contains("घीय") && lex.lookup("घीय").is_none());
    assert!(lex.contains("सङ्घीय"));
    assert!(!has_supported_analysis("घीय"));
    for word in ["संघीय", "सङ्घीय", "संघीयमा", "सङ्घीयमा"]
    {
        assert!(
            analyze_affixes(word).iter().all(|a| a.root != "घीय"),
            "{word}"
        );
        assert_ne!(decompose(word).root, "घीय", "{word}");
    }
    let supported = best_analysis("प्रशासनमा").unwrap();
    assert_eq!(supported.root, "शासन");
    assert_eq!(supported.prefixes, ["प्र"]);
    assert!(has_supported_analysis("मच्छिन्द्रनाथको"));
}

#[test]
fn pronoun_suffix_splits_require_an_explicit_derivation() {
    for word in ["हामी", "तिमी", "हामीको"] {
        let m = decompose(word);
        assert!(!m.suffixes.contains(&"ई".to_string()), "{word}: {m:?}");
        assert!(
            lookup_root_candidates(word)
                .iter()
                .all(|c| !c.suffixes.contains(&"ई".to_string())),
            "{word}"
        );
    }
    for (word, root) in [("तिनी", "तिन"), ("नेपाली", "नेपाल")] {
        let m = decompose(word);
        assert_eq!(m.root, root);
        assert!(m.suffixes.contains(&"ई".to_string()));
    }
}

#[test]
fn affix_analysis_exposes_stem_support_and_exact_concatenation() {
    use varnavinyas_shabda::{StemSupport, analyze_affixes};

    let prakriti = analyze_affixes("प्रकृतिको");
    let exact = prakriti
        .iter()
        .find(|a| a.stem == "प्रकृति" && a.suffixes == ["को"])
        .expect("प्रकृति + को analysis must exist");
    assert_eq!(exact.stem_support, StemSupport::Headword);
    assert!(exact.exact_suffix_concat);

    let overlap = prakriti
        .iter()
        .find(|a| a.stem == "प्रकृतिक")
        .expect("overlapping प्रकृतिक analysis expected");
    assert!(!overlap.exact_suffix_concat);

    let bhusima = analyze_affixes("भूसीमा");
    let bhusi = bhusima
        .iter()
        .find(|a| a.stem == "भूसी" && a.suffixes == ["मा"])
        .expect("भूसी + मा analysis expected");
    assert_eq!(bhusi.stem_support, StemSupport::SelfSibling);
    assert!(bhusi.exact_suffix_concat);

    let pustikama = analyze_affixes("पुस्तिकामा");
    let pustika = pustikama
        .iter()
        .find(|a| a.stem == "पुस्तिका" && a.suffixes == ["मा"])
        .expect("पुस्तिका + मा analysis expected");
    assert_eq!(pustika.stem_support, StemSupport::Headword);
    assert!(pustika.exact_suffix_concat);
}
