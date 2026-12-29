mod a;
mod aa;
mod final_ii_classes;
#[path = "hrasva_dirgha/helpers.rs"]
mod helpers;
mod i;
mod ii_suffix;
mod ps_abbreviations;
mod ps_final_u;
mod u;
mod uu;
mod verb_forms;
pub use verb_forms::{
    SPEC_FINAL_I_VERB_DIRGHA, SPEC_VERB_HRASVA, is_supported_uu_command, rule_final_i_verb_dirgha,
    rule_verb_hrasva,
};

// Academy source:
// docs/Notices-pages-77-99.md
// 3(क) नेपाली वर्णविन्यास -> pages 71-74 in the notice markdown/PDF transcription.
//
// Organization rule for this module family:
// - keep subsection code in Academy order: (अ), (आ), (इ), (ई), (उ), (ऊ)
// - keep numbered subrule comments beside the actual implementation site
// - keep broad fallback/helpers below specific numbered rules, in helper submodules

pub use a::{
    SPEC_DVI_TRI_HRASVA, SPEC_INITIAL_AAGANTUK_HRASVA, SPEC_INITIAL_ADJECTIVE_HRASVA,
    SPEC_INITIAL_AVYAYA_HRASVA, SPEC_INITIAL_NAME_HRASVA, SPEC_INITIAL_NUMBER_HRASVA,
    SPEC_INITIAL_ONOMATOPOEIC_HRASVA, SPEC_PREFIX_HRASVA, SPEC_PRONOUN, SPEC_SUFFIX_ELI,
    SPEC_SUFFIX_NU, SPEC_TADBHAV, rule_dvi_tri_hrasva, rule_initial_aagantuk_hrasva,
    rule_initial_adjective_hrasva, rule_initial_avyaya_hrasva, rule_initial_name_hrasva,
    rule_initial_number_hrasva, rule_initial_onomatopoeic_hrasva, rule_prefix_hrasva,
    rule_pronoun_vowel_length, rule_suffix_eli_hrasva, rule_suffix_nu_hrasva, rule_tadbhav_hrasva,
};
pub use aa::{
    SPEC_MEDIAL_AAGANTUK_NAME_HRASVA, SPEC_MEDIAL_ADJECTIVE_HRASVA, SPEC_MEDIAL_AVYAYA_HRASVA,
    SPEC_MEDIAL_DERIVED_NAME_HRASVA, SPEC_MEDIAL_ONOMATOPOEIC_HRASVA, SPEC_MEDIAL_PREFIX_HRASVA,
    SPEC_MEDIAL_SUFFIX_HRASVA, SPEC_MEDIAL_UNDERIVED_NAME_HRASVA, SPEC_PS_IYA_HRASVA_EXCEPTIONS,
    rule_medial_aagantuk_name_hrasva, rule_medial_adjective_hrasva, rule_medial_avyaya_hrasva,
    rule_medial_derived_name_hrasva, rule_medial_onomatopoeic_hrasva, rule_medial_prefix_hrasva,
    rule_medial_suffix_hrasva, rule_medial_underived_name_hrasva, rule_ps_iya_hrasva_exceptions,
};
pub use i::{
    SPEC_FINAL_HRASVA_ENDINGS, SPEC_FINAL_U_COMMAND, SPEC_KINSHIP, final_u_nominal_reading,
    rule_final_hrasva_endings, rule_final_u_command, rule_kinship_tadbhav,
};
pub use ps_abbreviations::{
    DOTTED_EXPLANATION as PS_ABBREVIATION_DOTTED_EXPLANATION,
    RULE_CODE as PS_ABBREVIATION_RULE_CODE, SPEC_PS_ABBREVIATION_HRASVA,
    is_joined_variant as is_joined_abbreviation_variant, normalize_dotted_abbreviation,
    rule_ps_abbreviation_hrasva,
};
pub use u::{
    SPEC_INITIAL_TATSAM_DIRGHA, SPEC_PREFIXED_TATSAM_DIRGHA, SPEC_SU_PREFIX_PRESERVES_DIRGHA,
    SPEC_SUFFIX_FAMILY_PRESERVES_DIRGHA, SPEC_SUFFIX_PRESERVES, rule_initial_tatsam_dirgha,
    rule_prefixed_tatsam_dirgha, rule_su_prefix_preserves_dirgha,
    rule_suffix_family_preserves_dirgha, rule_suffix_preserves_dirgha,
};
pub use uu::{
    SPEC_DIRGHA_ENDINGS, SPEC_FINAL_ADJECTIVE_DIRGHA, SPEC_FINAL_II_SUFFIX_DIRGHA,
    SPEC_FINAL_VATI_VI_DIRGHA, SPEC_KOSHA_BACKED, SPEC_REVIEWED_FINAL_DIRGHA,
    kosha_backed_dirgha_correction, rule_dirgha_endings, rule_final_adjective_dirgha,
    rule_final_ii_suffix_dirgha, rule_final_vati_vi_dirgha, rule_reviewed_final_dirgha,
};

/// Explanations for accepted forms, using the same lexical classes as correction.
/// Keep this conservative: an ending alone does not establish grammatical class.
pub(crate) fn accepted_form_note(word: &str) -> Option<crate::Explanation> {
    if let Some(entry) = final_ii_classes::lookup(word) {
        return Some(crate::Explanation::new(
            crate::Rule::VarnaVinyasNiyam(entry.rule_code),
            entry.explanation,
        ));
    }
    if ps_abbreviations::is_reviewed_joined(word) {
        return Some(crate::Explanation::new(
            crate::Rule::VarnaVinyasNiyam(ps_abbreviations::RULE_CODE),
            ps_abbreviations::JOINED_EXPLANATION,
        ));
    }
    if ps_final_u::is_reviewed_example(word) {
        return Some(crate::Explanation::new(
            crate::Rule::VarnaVinyasNiyam(ps_final_u::RULE_CODE),
            ps_final_u::EXPLANATION,
        ));
    }
    if a::PRONOUNS.contains(&word) {
        return Some(crate::Explanation::new(
            crate::Rule::VarnaVinyasNiyam("3(क)(ऊ)-7"),
            "सर्वनामको अन्त्यमा दीर्घ हुन्छ",
        ));
    }
    if i::FEM_KINSHIP_HRASVA_TO_DIRGHA
        .iter()
        .any(|(_, correct)| *correct == word)
    {
        return Some(crate::Explanation::new(
            crate::Rule::VarnaVinyasNiyam("3(क)(ऊ)-3"),
            "स्त्रीलिङ्ग नातागोता शब्दमा दीर्घ",
        ));
    }
    if helpers::final_classes::is_vidhyarthak_or_feminine_verb_dirgha(word) {
        let (code, description) = helpers::final_classes::final_dirgha_class_for(word, "ई/ऊ");
        return Some(crate::Explanation::new(
            crate::Rule::VarnaVinyasNiyam(code),
            description,
        ));
    }
    None
}
