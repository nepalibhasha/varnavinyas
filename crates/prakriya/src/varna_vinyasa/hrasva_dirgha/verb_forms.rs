//! Conservative verb evidence for the numbered vowel rules.
use super::helpers::hrasva_helpers;
use crate::{DiagnosticKind, Prakriya, Rule, RuleCategory, RuleSpec, Step};
use varnavinyas_akshar::{is_matra, is_svar};
use varnavinyas_kosha::{kosha, part_of_speech};

pub const SPEC_VERB_HRASVA: RuleSpec = RuleSpec {
    id: "hd-verb-hrasva",
    category: RuleCategory::HrasvaDirgha,
    kind: DiagnosticKind::Error,
    priority: 224,
    citation: Rule::VarnaVinyasNiyam("3(क)(अ)-8/3(क)(अ)-9/3(क)(आ)-7/3(क)(आ)-8/3(क)(इ)-8"),
    examples: &[("कीन्ने", "किन्ने"), ("खेलीने", "खेलिने"), ("लिनूपर्ने", "लिनुपर्ने")],
};

fn is_infinitive(word: &str) -> bool {
    let lex = kosha();
    word.ends_with("नु")
        && lex.is_correction_target(word)
        && lex
            .lookup(word)
            .is_some_and(|entry| part_of_speech::is_verb(entry.pos))
}

pub(super) fn has_supported_infinitive(stem: &str) -> bool {
    has_active_infinitive(stem) || (!stem.is_empty() && is_infinitive(&format!("{stem}इनु")))
}

fn has_active_infinitive(stem: &str) -> bool {
    if stem.is_empty() {
        return false;
    }
    [format!("{stem}नु"), format!("{stem}्नु"), format!("{stem}उनु")]
        .iter()
        .any(|candidate| is_infinitive(candidate))
}

fn has_active_or_negated_infinitive(stem: &str) -> bool {
    has_active_infinitive(stem) || stem.strip_prefix('न').is_some_and(has_active_infinitive)
}

fn has_supported_verb_form(word: &str) -> bool {
    if is_infinitive(word) {
        return true;
    }
    const VERB_ENDINGS: &[&str] = &[
        "ने",
        "न",
        "े",
        "दा",
        "दै",
        "न्छ",
        "न्छु",
        "न्छन्",
        "न्छौ",
        "न्छस्",
        "्छ",
        "्छु",
        "्छन्",
        "्छौ",
        "्छस्",
        "छ",
        "छु",
        "छन्",
        "छौ",
        "छस्",
        "्यो",
        "्यौ",
        "ेछ",
        "ेछु",
        "ेछन्",
        "ेछौ",
        "ेछस्",
        "एछ",
        "एछु",
        "एछन्",
        "एछौ",
        "एछस्",
        "ेको",
        "ेका",
        "ेकी",
        "ियो",
    ];
    VERB_ENDINGS.iter().any(|ending| {
        word.strip_suffix(ending).is_some_and(|stem| {
            has_active_or_negated_infinitive(stem)
                || (matches!(stem, "भ" | "नभ") && is_infinitive("हुनु"))
                || (matches!(stem, "ग" | "नग") && is_infinitive("जानु"))
        })
    })
}

pub fn rule_verb_hrasva(input: &str) -> Option<Prakriya> {
    let lex = kosha();
    if lex.is_rule_protected(input) {
        return None;
    }
    // 3(क)(अ)-8: धातुहरू सबै ह्रस्व हुन्छन् (e.g. कीन् -> किन्, सूत् -> सुत्).
    if input.ends_with('्') {
        if let Some(output) = hrasva_helpers::initial_dirgha_to_hrasva(input) {
            if is_infinitive(&format!("{output}नु")) {
                return correction(
                    input,
                    &output,
                    "3(क)(अ)-8",
                    "धातुहरूको सुरुको इकार/उकार ह्रस्व हुन्छ",
                );
            }
        }
    }
    if let Some(output) = hrasva_helpers::initial_dirgha_to_hrasva(input) {
        if has_supported_verb_form(&output) {
            return correction(
                input,
                &output,
                "3(क)(अ)-9",
                "क्रियापदको सुरुको इकार/उकार ह्रस्व हुन्छ",
            );
        }
    }
    // 3(क)(आ)-8: the passive इ/ि is short. The root must independently
    // support an infinitive; merely ending in ीने does not establish a verb.
    for (wrong, right) in [
        ("ीनु", "िनु"),
        ("ीने", "िने"),
        ("ीन", "िन"),
        ("ीन्छ", "िन्छ"),
        ("ीयो", "ियो"),
    ] {
        if let Some(stem) = input.strip_suffix(wrong) {
            let output = format!("{stem}{right}");
            if has_supported_infinitive(stem) && lex.is_correction_target(&output) {
                return correction(
                    input,
                    &output,
                    "3(क)(आ)-8",
                    "कर्म वा भाववाच्यका क्रियापदमा इकार ह्रस्व हुन्छ",
                );
            }
        }
    }
    // 3(क)(आ)-7: सबै क्रियापदहरू बिचमा ह्रस्व हुन्छन् (e.g. पढून् -> पढुन्, पाऊँछ -> पाउँछ, गरीस् -> गरिस्).
    for (wrong, right) in [("ून्", "ुन्"), ("ऊन्", "उन्"), ("ऊँछ", "उँछ"), ("ीस्", "िस्")]
    {
        if let Some(stem) = input.strip_suffix(wrong) {
            let supported = has_active_or_negated_infinitive(stem)
                || (matches!(stem, "हो" | "नहो") && is_infinitive("हुनु"));
            if supported {
                let output = format!("{stem}{right}");
                return correction(
                    input,
                    &output,
                    "3(क)(आ)-7",
                    "क्रियापदका बिचमा आउने इकार/उकार ह्रस्व हुन्छन्",
                );
            }
        }
    }
    // Bare पढ्नू/जानू are valid imperatives under the school grammar (म).
    // A joined obligation/modal participle uses the infinitive नु, not imperative नू.
    for aux in ["पर्ने", "पर्छ", "पर्यो", "परेको", "होस्", "हुन्छ", "भयो", "भएको"]
    {
        if let Some(infinitive) = input.strip_suffix(aux) {
            if let Some(stem) = infinitive.strip_suffix("नू") {
                let canonical = format!("{stem}नु");
                if is_infinitive(&canonical) {
                    let output = format!("{canonical}{aux}");
                    return correction(
                        input,
                        &output,
                        "3(क)(इ)-8",
                        "नु प्रत्यय भएको क्रियापदमा उकार ह्रस्व हुन्छ",
                    );
                }
            }
        }
    }
    // 3(क)(इ)-8: 'छु' प्रत्यय जोडिने समापिका क्रियापदको अन्त्यमा उकार ह्रस्व हुन्छ।
    if let Some(stem) = input.strip_suffix("छू") {
        if !stem.is_empty() {
            let output = format!("{stem}छु");
            if has_supported_verb_form(&output) {
                return correction(
                    input,
                    &output,
                    "3(क)(इ)-8",
                    "छु प्रत्यय जोडिने समापिका क्रियापदको अन्त्यमा उकार ह्रस्व हुन्छ",
                );
            }
        }
    }
    None
}

fn correction(
    input: &str,
    output: &str,
    code: &'static str,
    explanation: &str,
) -> Option<Prakriya> {
    Some(Prakriya::corrected(
        input,
        output,
        vec![Step::new(
            Rule::VarnaVinyasNiyam(code),
            explanation,
            input,
            output,
        )],
    ))
}

/// A long ई can mark a feminine predicate or an एर-equivalent converb under
/// PS (ब)/(भ), even when the short spelling is independently attested as a noun.
pub(super) fn is_supported_i_verb_form(word: &str) -> bool {
    fn positive(word: &str) -> bool {
        let Some(stem) = word.strip_suffix('ी').or_else(|| word.strip_suffix('ई')) else {
            return false;
        };
        has_supported_infinitive(stem)
            || match stem {
                "भ" => is_infinitive("हुनु"),
                "ग" => is_infinitive("जानु"),
                _ => false,
            }
    }
    positive(word) || word.strip_prefix('न').is_some_and(positive)
}

/// A long final ऊ marks a command or wish under PS (म): खाऊ, देखाऊ, नदेखाऊ.
/// The stem must end in a vowel and its infinitive must be a dictionary verb:
/// -उनु (देखाउनु, पिउनु), or -नु after आ (खानु).
///
/// Consonant stems never take an independent ऊ (पढ gives पढ, not पढऊ). Stems
/// that change their vowel (देऊ from दिनु, धोऊ from धुनु) are not covered yet.
pub fn is_supported_uu_command(word: &str) -> bool {
    fn positive(stem: &str) -> bool {
        let Some(last) = stem.chars().next_back() else {
            return false;
        };
        (is_matra(last) || is_svar(last))
            && (is_infinitive(&format!("{stem}उनु"))
                || (matches!(last, 'ा' | 'आ') && is_infinitive(&format!("{stem}नु"))))
    }
    if word.contains(char::is_whitespace) {
        return false;
    }
    word.strip_suffix('ऊ')
        .is_some_and(|stem| positive(stem) || stem.strip_prefix('न').is_some_and(positive))
}

pub const SPEC_FINAL_I_VERB_DIRGHA: RuleSpec = RuleSpec {
    id: "hd-final-i-verb-dirgha",
    category: RuleCategory::HrasvaDirgha,
    kind: DiagnosticKind::Error,
    priority: 239,
    citation: Rule::VarnaVinyasNiyam("PS-Saisanik-ह्रस्वदीर्घ-(ब)/(भ)"),
    examples: &[("दिइ", "दिई"), ("नभइ", "नभई")],
};

/// Without sentence parsing, correct only unsupported short spellings. Known
/// nouns/adverbs such as भइ, मिलाइ, पारि and लेखि retain their own meanings.
pub fn rule_final_i_verb_dirgha(input: &str) -> Option<Prakriya> {
    let lex = kosha();
    if lex.is_rule_protected(input) || varnavinyas_akshar::split_aksharas(input).len() < 2 {
        return None;
    }
    let output = if let Some(stem) = input.strip_suffix('ि') {
        format!("{stem}ी")
    } else if let Some(stem) = input.strip_suffix('इ') {
        format!("{stem}ई")
    } else {
        return None;
    };
    if !lex.is_correction_target(&output) || !is_supported_i_verb_form(&output) {
        return None;
    }
    // Existing numbered final-vowel rules retain their reason when they
    // already recover this form, rather than gaining a duplicate fallback.
    if super::rule_reviewed_final_dirgha(input).is_some_and(|hit| hit.output == output)
        || super::rule_pronoun_vowel_length(input).is_some_and(|hit| hit.output == output)
        || super::rule_final_ii_suffix_dirgha(input).is_some_and(|hit| hit.output == output)
        || super::rule_final_adjective_dirgha(input).is_some_and(|hit| hit.output == output)
        || super::rule_final_vati_vi_dirgha(input).is_some_and(|hit| hit.output == output)
        || super::rule_dirgha_endings(input).is_some_and(|hit| hit.output == output)
    {
        return None;
    }
    correction(
        input,
        &output,
        "PS-Saisanik-ह्रस्वदीर्घ-(ब)/(भ)",
        "शैक्षणिक व्याकरण (ब)/(भ): स्त्रीलिङ्गी समापक क्रिया र एरको सट्टा आउने कृदन्तको अन्त्यमा ईकार दीर्घ हुन्छ",
    )
}
