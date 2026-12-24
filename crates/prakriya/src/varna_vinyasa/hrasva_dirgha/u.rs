use super::helpers::hrasva_helpers;
use crate::model::prakriya::Prakriya;
use crate::model::rule::Rule;
use crate::model::rule_spec::{DiagnosticKind, RuleCategory, RuleSpec};
use crate::model::step::Step;
use varnavinyas_shabda::{Origin, classify, decompose};

// -----------------------------------------------------------------------------
// 3(क)(ई) शब्दका सुरुमा दीर्घ ईकार/ऊकारको प्रयोग
// Rule-book map:
// - 1  implemented conservatively in `rule_initial_tatsam_dirgha`
// - 2  implemented in `rule_su_prefix_preserves_dirgha`
// -----------------------------------------------------------------------------
// 3(क)(उ) शब्दका बिचमा दीर्घ ईकार/ऊकारको प्रयोग
// Rule-book map:
// - 1  implemented in `rule_suffix_preserves_dirgha`
// - 2  implemented in `rule_suffix_family_preserves_dirgha`
// -----------------------------------------------------------------------------
pub const SPEC_INITIAL_TATSAM_DIRGHA: RuleSpec = RuleSpec {
    id: "hd-initial-tatsam-dirgha",
    category: RuleCategory::HrasvaDirgha,
    kind: DiagnosticKind::Error,
    priority: 218,
    citation: Rule::VarnaVinyasNiyam("3(क)(ई)-1"),
    examples: &[("इश्वर", "ईश्वर"), ("भुमि", "भूमि")],
};

pub const SPEC_SU_PREFIX_PRESERVES_DIRGHA: RuleSpec = RuleSpec {
    id: "hd-su-prefix-preserves-dirgha",
    category: RuleCategory::HrasvaDirgha,
    kind: DiagnosticKind::Error,
    priority: 219,
    citation: Rule::VarnaVinyasNiyam("3(क)(ई)-2"),
    examples: &[("सुक्ति", "सूक्ति"), ("सुक्त", "सूक्त")],
};

pub const SPEC_PREFIXED_TATSAM_DIRGHA: RuleSpec = RuleSpec {
    id: "hd-prefixed-tatsam-dirgha",
    category: RuleCategory::HrasvaDirgha,
    kind: DiagnosticKind::Error,
    priority: 216,
    citation: Rule::VarnaVinyasNiyam("3(क)(ई)-1"),
    examples: &[("सुसुचित", "सुसूचित"), ("अमुल्य", "अमूल्य")],
};

pub const SPEC_SUFFIX_PRESERVES: RuleSpec = RuleSpec {
    id: "hd-suffix-preserves",
    category: RuleCategory::HrasvaDirgha,
    kind: DiagnosticKind::Error,
    priority: 217,
    citation: Rule::VarnaVinyasNiyam("3(क)(उ)-1"),
    examples: &[("पुर्वी", "पूर्वी"), ("पुर्वीय", "पूर्वीय")],
};

pub const SPEC_SUFFIX_FAMILY_PRESERVES_DIRGHA: RuleSpec = RuleSpec {
    id: "hd-suffix-family-preserves-dirgha",
    category: RuleCategory::HrasvaDirgha,
    kind: DiagnosticKind::Error,
    priority: 221,
    citation: Rule::VarnaVinyasNiyam("3(क)(उ)-2"),
    examples: &[("एकिकरण", "एकीकरण"), ("एकिकृत", "एकीकृत")],
};

pub fn rule_initial_tatsam_dirgha(input: &str) -> Option<Prakriya> {
    let output = hrasva_helpers::initial_hrasva_to_dirgha(input)?;
    if rule_su_prefix_preserves_dirgha(input).is_some() {
        return None;
    }
    let kosha = varnavinyas_kosha::kosha();

    if kosha.contains(input) || !kosha.contains(&output) {
        return None;
    }

    if !matches!(classify(&output), Origin::Tatsam) {
        return None;
    }

    let morphology = decompose(&output);
    if !morphology.prefixes.is_empty() || !morphology.suffixes.is_empty() {
        return None;
    }

    Some(Prakriya::corrected(
        input,
        &output,
        vec![Step::new(
            Rule::VarnaVinyasNiyam("3(क)(ई)-1"),
            "संस्कृतबाट नेपालीमा जस्ताको तस्तै आएका शब्दका सुरुमा दीर्घ हुन्छ",
            input,
            &output,
        )],
    ))
}

pub fn rule_su_prefix_preserves_dirgha(input: &str) -> Option<Prakriya> {
    let lex = varnavinyas_kosha::kosha();
    if !input.starts_with("सु") {
        return None;
    }

    let output = input.replacen("सु", "सू", 1);
    let base_tail = output.strip_prefix("सू")?;
    let base = format!("उ{base_tail}");

    if !lex.contains(&output) || !lex.contains(&base) {
        return None;
    }
    if lex.lookup(&output).is_none()
        || !matches!(classify(&output), Origin::Tatsam)
        || !matches!(classify(&base), Origin::Tatsam)
        || lex
            .lookup(&base)
            .is_none_or(|entry| entry.pos.starts_with("उपसर्ग"))
    {
        return None;
    }

    Some(Prakriya::corrected(
        input,
        &output,
        vec![Step::new(
            Rule::VarnaVinyasNiyam("3(क)(ई)-2"),
            "उकारादि शब्दमा 'सु' उपसर्ग लागेर बनेका शब्दमा सुरुमा दीर्घ हुन्छ",
            input,
            &output,
        )],
    ))
}

pub fn rule_prefixed_tatsam_dirgha(input: &str) -> Option<Prakriya> {
    const PREFIXES: &[&str] = &[
        "प्रति",
        "अभि",
        "अधि",
        "अनु",
        "अति",
        "परि",
        "उप",
        "सम्",
        "महा",
        "अन",
        "सु",
        "कु",
        "वि",
        "नि",
        "प्र",
        "सं",
        "अ",
    ];

    if !input.contains(['ि', 'ु', 'इ', 'उ']) {
        return None;
    }
    if rule_su_prefix_preserves_dirgha(input).is_some() {
        return None;
    }

    let lex = varnavinyas_kosha::kosha();
    if lex.contains(input) || lex.lookup(input).is_some() {
        return None;
    }

    for &prefix in PREFIXES {
        let Some(rest) = input.strip_prefix(prefix) else {
            continue;
        };
        if rest.chars().count() < 2 {
            continue;
        }
        let Some(dirgha_rest) = hrasva_helpers::initial_hrasva_to_dirgha(rest) else {
            continue;
        };
        let output = format!("{prefix}{dirgha_rest}");
        if output == input {
            continue;
        }
        if !lex.is_correction_target(&output)
            || lex.lookup(&output).is_none()
            || lex.lookup(&dirgha_rest).is_none()
        {
            continue;
        }
        if !matches!(classify(&dirgha_rest), Origin::Tatsam)
            || !matches!(classify(&output), Origin::Tatsam)
        {
            continue;
        }

        return Some(Prakriya::corrected(
            input,
            &output,
            vec![Step::new(
                Rule::VarnaVinyasNiyam("3(क)(ई)-1"),
                "संस्कृत उपसर्गपछि आउने तत्सम मूल शब्दको सुरुको दीर्घ ई/ऊ यथावत् रहन्छ",
                input,
                &output,
            )],
        ));
    }

    None
}

pub fn rule_suffix_preserves_dirgha(input: &str) -> Option<Prakriya> {
    if hrasva_helpers::is_ps_iya_hrasva_exception(input) {
        return None;
    }

    static KNOWN_CORRECTIONS: &[(&str, &str, &str)] = &[
        ("पुर्वी", "पूर्वी", "प्रत्यय -ई ले दीर्घ: पूर्व + ई = पूर्वी"),
        ("पुर्वीय", "पूर्वीय", "प्रत्यय -ईय ले दीर्घ: पूर्व + ईय = पूर्वीय"),
    ];

    let is_known_correction = KNOWN_CORRECTIONS
        .iter()
        .any(|&(wrong, _, _)| input == wrong);
    if !is_known_correction && !input.ends_with("िय") && !input.ends_with("िन") {
        return None;
    }
    for &(wrong, correct, desc) in KNOWN_CORRECTIONS {
        if input == wrong {
            return Some(Prakriya::corrected(
                input,
                correct,
                vec![Step::new(
                    Rule::VarnaVinyasNiyam("3(क)(उ)-1"),
                    desc,
                    input,
                    correct,
                )],
            ));
        }
    }

    let lex = varnavinyas_kosha::kosha();
    if lex.contains(input) || lex.lookup(input).is_some() {
        return None;
    }

    // Academy 3(क)(उ)-1: अनीय, ईय, ईन प्रत्यय लागेका तत्सम शब्दमा बिचमा दीर्घ हुन्छ।
    for &(wrong_suffix, correct_suffix, desc) in &[
        ("िय", "ीय", "अनीय/ईय प्रत्यय लागेका तत्सम शब्दमा बिचमा दीर्घ हुन्छ"),
        ("िन", "ीन", "ईन प्रत्यय लागेका तत्सम शब्दमा बिचमा दीर्घ हुन्छ"),
    ] {
        if let Some(stem) = input.strip_suffix(wrong_suffix) {
            if stem.chars().count() < 2 {
                continue;
            }
            let output = format!("{stem}{correct_suffix}");
            if let Some(entry) = lex.lookup(&output) {
                let supported_origin = matches!(classify(&output), Origin::Tatsam)
                    || entry.pos.contains("+ईय]")
                    || entry.pos.contains("+ईन]")
                    || entry.pos.contains("+अनीय]");
                if lex.is_correction_target(&output) && supported_origin {
                    return Some(Prakriya::corrected(
                        input,
                        &output,
                        vec![Step::new(
                            Rule::VarnaVinyasNiyam("3(क)(उ)-1"),
                            desc,
                            input,
                            &output,
                        )],
                    ));
                }
            }
        }
    }

    None
}

pub fn rule_suffix_family_preserves_dirgha(input: &str) -> Option<Prakriya> {
    const SUFFIX_PATTERNS: &[(&str, &str)] = &[
        ("िकरण", "ीकरण"),
        ("िकृत", "ीकृत"),
        ("िकार", "ीकार"),
        ("िभवन", "ीभवन"),
        ("िभूत", "ीभूत"),
        ("िभाव", "ीभाव"),
    ];

    if !SUFFIX_PATTERNS
        .iter()
        .any(|&(wrong, _)| input.ends_with(wrong))
    {
        return None;
    }
    let lex = varnavinyas_kosha::kosha();
    if lex.contains(input) {
        return None;
    }

    for &(wrong, correct) in SUFFIX_PATTERNS {
        if !input.ends_with(wrong) {
            continue;
        }
        let output = input.replacen(wrong, correct, 1);
        if !lex.contains(&output) {
            continue;
        }

        return Some(Prakriya::corrected(
            input,
            &output,
            vec![Step::new(
                Rule::VarnaVinyasNiyam("3(क)(उ)-2"),
                "करण, कृत, कार, भवन, भूत, भावसँग जोडिएका शब्दमा बिचमा दीर्घ हुन्छ",
                input,
                &output,
            )],
        ));
    }

    None
}
