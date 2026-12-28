//! Closer dictionary words that compete with a श/ष → स or क्ष/छ rewrite.
use super::{rule_ksha_chhya, rule_sibilant};
use crate::correction_table;
use crate::model::prakriya::Prakriya;
use crate::model::rule::Rule;
use crate::model::step::Step;
use crate::varna_vinyasa::hrasva_dirgha::rule_tadbhav_hrasva;
use varnavinyas_kosha::kosha;

const VOWEL_LENGTH_PAIRS: &[(char, char)] = &[('ि', 'ी'), ('ु', 'ू'), ('इ', 'ई'), ('उ', 'ऊ')];

/// Offer a closer dictionary word when a consonant rewrite may have changed the
/// wrong letter.
///
/// `पछी` is one vowel from `पछि` ("after") and one consonant from `पक्षी`
/// ("bird"). `गनेश` is one letter from `गणेश` and from the colloquial `गनेस`. The
/// spelling alone does not decide between them, so this hit is non-blocking.
/// The consonant rule still reports its own word as an alternate reason.
pub fn rule_competing_spelling(input: &str) -> Option<Prakriya> {
    let has_rewritten_letter =
        ['श', 'ष', 'छ'].iter().any(|c| input.contains(*c)) || input.contains("क्ष");
    if !has_rewritten_letter {
        return None;
    }
    // Other sibilant subrules, such as महिश → महिष, rest on their own context.
    let rewrite = rule_sibilant(input)
        .filter(|hit| {
            hit.steps
                .iter()
                .any(|step| matches!(step.rule.code(), "3(ग)(अ)-8" | "3(ग)(अ)-9"))
        })
        .or_else(|| rule_ksha_chhya(input))?;
    // The reviewed pair इक्षा → इच्छा (docs/tests/gold.toml) is not in doubt,
    // although the rarer ईक्षा is also a headword.
    if rewrite.output.starts_with("इच्छ") {
        return None;
    }
    let output = closer_headword(input).filter(|word| *word != rewrite.output)?;
    // A numbered vowel rule that reaches the same word is firmer evidence
    // (ईच्छा → इच्छा, शीर → शिर), so leave that correction as an error.
    if rule_tadbhav_hrasva(input).is_some_and(|hit| hit.output == output) {
        return None;
    }
    Some(Prakriya::corrected(
        input,
        &output,
        vec![Step::new(
            Rule::ShuddhaAshuddha("unknown"),
            "नजिकका एकभन्दा बढी शब्द सम्भव छन्; सन्दर्भअनुसार छान्नुहोस्",
            input,
            &output,
        )],
    ))
}

/// A headword that differs from `input` only by one न → ण or one vowel length.
fn closer_headword(input: &str) -> Option<String> {
    let lex = kosha();
    let chars: Vec<char> = input.chars().collect();
    chars.iter().enumerate().find_map(|(i, &c)| {
        let replacement = if c == 'न' {
            'ण'
        } else {
            VOWEL_LENGTH_PAIRS.iter().find_map(|&(short, long)| {
                if c == short {
                    Some(long)
                } else if c == long {
                    Some(short)
                } else {
                    None
                }
            })?
        };
        let mut candidate = chars.clone();
        candidate[i] = replacement;
        let candidate: String = candidate.into_iter().collect();
        // शहीद is a headword, but the Academy table corrects it to सहिद.
        (lex.lookup(&candidate).is_some()
            && lex.is_correction_target(&candidate)
            && !correction_table::contains(&candidate))
        .then_some(candidate)
    })
}
