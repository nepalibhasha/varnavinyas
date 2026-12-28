use super::helpers::{exact_headword_supported, final_classes, hrasva_helpers};
use super::verb_forms::is_supported_uu_command;
use crate::model::prakriya::Prakriya;
use crate::model::rule::Rule;
use crate::model::rule_spec::{DiagnosticKind, RuleCategory, RuleSpec};
use crate::model::step::Step;
use varnavinyas_shabda::{Origin, classify};

// -----------------------------------------------------------------------------
// 3(क)(इ) शब्दका अन्त्यमा ह्रस्व इकार/उकारको प्रयोग
// Rule-book map:
// - 1  implemented in `rule_kinship_tadbhav` (masculine kinship hrasva)
// - 2  implemented/shared in `rule_final_hrasva_endings`
// - 3  implemented/shared in `rule_final_hrasva_endings`
// - 4  implemented/shared in `rule_final_hrasva_endings`
// - 5  implemented/shared in `rule_final_hrasva_endings`
// - 6  partial/shared in `rule_final_hrasva_endings`
// - 7  implemented/shared in `rule_final_hrasva_endings`
// - 8  implemented in `verb_forms::rule_verb_hrasva` for -नू+aux and -छू finite forms;
//      context-dependent bare नू imperatives remain intentionally preserved
// - 9  implemented/shared in `rule_final_hrasva_endings`
// PS (म) commands (खाऊ, देखाऊ) are excluded from 2 and 3; see `rule_final_u_command`.
// -----------------------------------------------------------------------------
pub const SPEC_KINSHIP: RuleSpec = RuleSpec {
    id: "hd-kinship",
    category: RuleCategory::HrasvaDirgha,
    kind: DiagnosticKind::Error,
    priority: 250,
    citation: Rule::VarnaVinyasNiyam("3(क)(इ)-1"),
    examples: &[("दाजू", "दाजु"), ("भाउजु", "भाउजू")],
};

pub const SPEC_FINAL_HRASVA_ENDINGS: RuleSpec = RuleSpec {
    id: "hd-final-hrasva-endings",
    category: RuleCategory::HrasvaDirgha,
    kind: DiagnosticKind::Error,
    priority: 245,
    citation: Rule::VarnaVinyasNiyam("3(क)(इ)"),
    examples: &[("आलू", "आलु"), ("गराई", "गराइ"), ("अगाडी", "अगाडि")],
};

pub const SPEC_FINAL_U_COMMAND: RuleSpec = RuleSpec {
    id: "hd-final-u-command",
    category: RuleCategory::HrasvaDirgha,
    kind: DiagnosticKind::Ambiguous,
    priority: 244,
    citation: Rule::VarnaVinyasNiyam("3(क)(इ)/3(क)(ऊ)-10"),
    examples: &[("टिकाऊ", "टिकाउ"), ("खाउ", "खाऊ")],
};

// Academy 3(क)(ऊ)-3, shared with explanations for accepted forms.
pub(super) const FEM_KINSHIP_HRASVA_TO_DIRGHA: &[(&str, &str)] = &[
    ("भाउजु", "भाउजू"),
    ("फुपु", "फुपू"),
    ("सासु", "सासू"),
    ("बुहारि", "बुहारी"),
    ("जेठानि", "जेठानी"),
    ("कान्छि", "कान्छी"),
];

pub fn rule_kinship_tadbhav(input: &str) -> Option<Prakriya> {
    let origin = classify(input);
    if !matches!(origin, Origin::Tadbhav | Origin::Deshaj) {
        return None;
    }

    static KINSHIP_HRASVA_BASES: &[(&str, &str, &str)] = &[
        ("दीदी", "दिदी", "तद्भव नातागोता शब्दमा सुरुको इ ह्रस्व हुन्छ"),
        ("बहीनी", "बहिनी", "तद्भव नातागोता शब्दमा शब्दमध्यको इ ह्रस्व हुन्छ"),
        ("मीतिनी", "मितिनी", "तद्भव नातागोता शब्दमा मूल इ ह्रस्व हुन्छ"),
        ("मीतिनि", "मितिनी", "तद्भव नातागोता शब्दमा मूल इ ह्रस्व हुन्छ"),
    ];

    for &(wrong_base, correct_base, desc) in KINSHIP_HRASVA_BASES {
        if let Some(rest) = input.strip_prefix(wrong_base) {
            let output = format!("{correct_base}{rest}");
            return Some(Prakriya::corrected(
                input,
                &output,
                vec![Step::new(
                    Rule::VarnaVinyasNiyam("3(क)(अ)-12"),
                    desc,
                    input,
                    &output,
                )],
            ));
        }
    }

    static MASC_KINSHIP_DIRGHA_TO_HRASVA: &[(&str, &str)] = &[
        ("दाजू", "दाजु"),
        ("बाबू", "बाबु"),
        ("भिनाजू", "भिनाजु"),
        ("साहू", "साहु"),
    ];

    for &(wrong, correct) in MASC_KINSHIP_DIRGHA_TO_HRASVA {
        if input == wrong {
            return Some(Prakriya::corrected(
                input,
                correct,
                vec![Step::new(
                    Rule::VarnaVinyasNiyam("3(क)(इ)-1"),
                    "पुलिङ्ग नातागोता शब्दमा ह्रस्व",
                    input,
                    correct,
                )],
            ));
        }
    }

    for &(wrong, correct) in FEM_KINSHIP_HRASVA_TO_DIRGHA {
        if input == wrong {
            return Some(Prakriya::corrected(
                input,
                correct,
                vec![Step::new(
                    Rule::VarnaVinyasNiyam("3(क)(ऊ)-3"),
                    "स्त्रीलिङ्ग नातागोता शब्दमा दीर्घ",
                    input,
                    correct,
                )],
            ));
        }
    }

    None
}

fn rule_final_aain_yain_hrasva(input: &str, lex: &varnavinyas_kosha::Kosha) -> Option<Prakriya> {
    if lex.lookup(input).is_some() {
        return None;
    }

    if let Some(stem) = (input.ends_with("ाईँ") || input.ends_with("याईँ"))
        .then(|| input.strip_suffix("ईँ"))
        .flatten()
    {
        let output = format!("{stem}इँ");
        let cited_aain = matches!(output.as_str(), "मुख्याइँ" | "मुख्र्याइँ");
        let headword_aain = lex.lookup(&output).is_some_and(|entry| {
            !lex.contains(input) || entry.pos.contains("+आइँ") || entry.pos.contains("+याइँ")
        });
        if cited_aain || (lex.is_correction_target(&output) && headword_aain) {
            return Some(Prakriya::corrected(
                input,
                &output,
                vec![Step::new(
                    Rule::VarnaVinyasNiyam("3(क)(इ)-3"),
                    "आइ, आइँ, याइ, याइँ, आउ, नु प्रत्यय लागेका शब्दहरू अन्त्यमा ह्रस्व हुन्छन्",
                    input,
                    &output,
                )],
            ));
        }
    }

    if input.ends_with("याई") && !lex.contains(input) {
        let stem = input.strip_suffix('ई')?;
        let nasal_hrasva = format!("{stem}इँ");
        if matches!(nasal_hrasva.as_str(), "मुख्याइँ" | "मुख्र्याइँ")
        {
            return Some(Prakriya::corrected(
                input,
                &nasal_hrasva,
                vec![Step::new(
                    Rule::VarnaVinyasNiyam("3(क)(इ)-3"),
                    "आइ, आइँ, याइ, याइँ, आउ, नु प्रत्यय लागेका शब्दहरू अन्त्यमा ह्रस्व हुन्छन्",
                    input,
                    &nasal_hrasva,
                )],
            ));
        }

        let plain_hrasva = format!("{stem}इ");
        if !lex.contains(&plain_hrasva) && lex.lookup(&nasal_hrasva).is_some() {
            return Some(Prakriya::corrected(
                input,
                &nasal_hrasva,
                vec![Step::new(
                    Rule::VarnaVinyasNiyam("3(क)(इ)-3"),
                    "आइ, आइँ, याइ, याइँ, आउ, नु प्रत्यय लागेका शब्दहरू अन्त्यमा ह्रस्व हुन्छन्",
                    input,
                    &nasal_hrasva,
                )],
            ));
        }
    }

    None
}

/// Short nouns and adjectives that the sources list by name and that share a
/// spelling with a command once the final उ is lengthened. A dictionary match
/// alone is not enough: बनाउ and बचाउ are headwords, but बनाऊ and बचाऊ are
/// everyday commands.
const SOURCE_LISTED_U_NOMINALS: &[&str] = &[
    "घेराउ",  // PS (ञ), Notice 3(क)(इ)-3
    "पक्राउ", // Notice 3(क)(इ)-3
    "टिकाउ", // PS (ञ)
    "बिकाउ", // PS (ञ), (ढ)
    "केराउ",  // PS (ढ), Notice 3(क)(इ)-2
    "भाउ",   // PS (ढ)
    "दाउ",   // PS (ढ)
];

/// Short spellings of the commands that PS (म) lists with ऊ (खाऊ, गाऊ, जाऊ) and
/// Notice 3(ग)(आ)-ओ-2 lists with ओ (जाओ, खाओ, गाओ).
const SOURCE_LISTED_SHORT_COMMANDS: &[(&str, &str)] =
    &[("खाउ", "खाऊ"), ("गाउ", "गाऊ"), ("जाउ", "जाऊ")];

/// Non-blocking suggestions for a word that may be a command. Without the
/// sentence, टिकाऊ can be a command or the adjective टिकाउ, and खाउ can be a
/// short spelling of खाऊ or of खाओ.
pub fn rule_final_u_command(input: &str) -> Option<Prakriya> {
    if let Some(nominal) = final_u_nominal_reading(input) {
        return SOURCE_LISTED_U_NOMINALS
            .contains(&nominal.output.as_str())
            .then_some(nominal);
    }

    let (negation, positive) = match input.strip_prefix('न') {
        Some(rest) => ("न", rest),
        None => ("", input),
    };
    let (_, long) = SOURCE_LISTED_SHORT_COMMANDS
        .iter()
        .find(|(short, _)| *short == positive)?;
    let output = format!("{negation}{long}");
    Some(Prakriya::corrected(
        input,
        &output,
        vec![Step::new(
            Rule::VarnaVinyasNiyam("3(क)(ऊ)-10"),
            "आज्ञार्थक क्रियापदको अन्त्यमा उकार दीर्घ हुन्छ",
            input,
            &output,
        )],
    ))
}

/// The short noun or adjective behind a word that also reads as a command
/// (घेराऊ → घेराउ). Callers need separate evidence, such as a case ending,
/// before treating this as a correction.
pub fn final_u_nominal_reading(input: &str) -> Option<Prakriya> {
    if !is_supported_uu_command(input) {
        return None;
    }
    let lex = varnavinyas_kosha::kosha();
    final_hrasva_correction(input)
        .filter(|p| lex.lookup(&p.output).is_some() && lex.is_correction_target(&p.output))
        .map(|p| p.with_metadata(RuleCategory::HrasvaDirgha, DiagnosticKind::Ambiguous))
}

pub fn rule_final_hrasva_endings(input: &str) -> Option<Prakriya> {
    // PS (म) keeps a command's final ऊ long, so the noun rules below must not
    // claim it. This covers both 3(क)(इ)-2 (केराऊ) and 3(क)(इ)-3 (देखाऊ).
    if is_supported_uu_command(input) {
        return None;
    }
    final_hrasva_correction(input)
}

fn final_hrasva_correction(input: &str) -> Option<Prakriya> {
    let lex = varnavinyas_kosha::kosha();
    if let Some(p) = rule_final_aain_yain_hrasva(input, lex) {
        return Some(p);
    }

    let output = hrasva_helpers::replace_final_dirgha_with_hrasva(input);
    if output == input {
        return None;
    }
    // Exact reviewed source examples beat the generic imperative-नू guard.
    // The source itself establishes these targets even if kosha lacks a form.
    if super::ps_final_u::is_reviewed_example(&output) {
        return Some(Prakriya::corrected(
            input,
            &output,
            vec![Step::new(
                Rule::VarnaVinyasNiyam(super::ps_final_u::RULE_CODE),
                super::ps_final_u::EXPLANATION,
                input,
                &output,
            )],
        ));
    }
    if input.ends_with("नू") {
        return None;
    }
    if final_classes::is_known_correct_final_dirgha(input) {
        return None;
    }
    // PS (ट), and Notice 3(क)(इ)-6, explicitly keep लाई long. A lexical
    // noun such as मलाई is valid too; it must not be mistaken for an आइ noun.
    if input == "लाई"
        || input.strip_suffix("लाई").is_some_and(|base| {
            !base.is_empty()
                && (lex.is_correction_target(base)
                    || varnavinyas_shabda::has_supported_analysis(base))
        })
    {
        return None;
    }
    // गराई -> गराइ is the exact nominal example for this rule. Beyond that
    // default, lexical infinitive evidence prevents inventing a nominal role
    // for a valid feminine predicate or converb (मिलाई, पकाई, बनाई, नभई).
    if input != "गराई" && super::verb_forms::is_supported_i_verb_form(input) {
        return None;
    }
    // Academy 3(क)(इ)-6: attached -देखी vibhakti (after a supported host, not bare देखी/नदेखी).
    if let Some(base) = input.strip_suffix("देखी") {
        if !base.is_empty()
            && base != "न"
            && !lex.contains(input)
            && lex.lookup(input).is_none()
            && (lex.is_correction_target(base) || varnavinyas_shabda::has_supported_analysis(base))
        {
            return Some(Prakriya::corrected(
                input,
                &output,
                vec![Step::new(
                    Rule::VarnaVinyasNiyam("3(क)(इ)-6"),
                    "लाई, की, री, नीबाहेक अन्य विभक्तिहरू अन्त्यमा ह्रस्व हुन्छन्",
                    input,
                    &output,
                )],
            ));
        }
    }
    if !lex.contains(&output) {
        return None;
    }

    let (rule_ref, description) = final_classes::final_hrasva_class_for(&output)?;
    if rule_ref == "3(क)(इ)-9" && exact_headword_supported(input) {
        return None;
    }
    Some(Prakriya::corrected(
        input,
        &output,
        vec![Step::new(
            Rule::VarnaVinyasNiyam(rule_ref),
            &description,
            input,
            &output,
        )],
    ))
}
