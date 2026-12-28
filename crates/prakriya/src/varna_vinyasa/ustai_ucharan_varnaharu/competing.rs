//! Closer dictionary words that compete with a श/ष → स or क्ष/छ rewrite.
use super::{SPEC_COMPETING_SPELLING, rule_ksha_chhya, rule_sibilant};
use crate::correction_table;
use crate::model::prakriya::Prakriya;
use crate::model::rule::Rule;
use crate::model::step::Step;
use varnavinyas_kosha::kosha;

const VOWEL_LENGTH_PAIRS: &[(char, char)] = &[('ि', 'ी'), ('ु', 'ू'), ('इ', 'ई'), ('उ', 'ऊ')];

/// Offer a closer dictionary word when a consonant rewrite may have changed the
/// wrong letter.
///
/// `पछी` is one vowel from `पछि` ("after") and one consonant from `पक्षी`
/// ("bird"). `गनेश` is one letter from `गणेश` and from the colloquial `गनेस`. The
/// spelling alone does not decide between them, so this hit is non-blocking.
/// The consonant rule still reports its own word as an alternate reason.
///
/// The engine drops this hit when a firmer rule gives the same word (ईच्छा →
/// इच्छा, शीर → शिर).
pub fn rule_competing_spelling(input: &str) -> Option<Prakriya> {
    // Cheap checks first: this runs on every word, including छ, हुन्छ and देश.
    let has_sibilant = input.contains(['श', 'ष']);
    if !(has_sibilant || input.contains('छ')) || !input.contains(is_replaceable) {
        return None;
    }
    // The reviewed pair इक्षा → इच्छा (docs/tests/gold.toml) is not in doubt,
    // although the rarer ईक्षा is also a headword.
    if input == "इक्षा" || kosha().lookup(input).is_some() {
        return None;
    }
    let output = closer_headword(input)?;

    // Other sibilant subrules, such as महिश → महिष, rest on their own context.
    let rewrite = has_sibilant
        .then(|| rule_sibilant(input))
        .flatten()
        .filter(|hit| {
            hit.steps
                .iter()
                .any(|step| matches!(step.rule.code(), "3(ग)(अ)-8" | "3(ग)(अ)-9"))
        })
        .or_else(|| rule_ksha_chhya(input))?;
    if rewrite.output == output {
        return None;
    }
    let correction = Prakriya::corrected(
        input,
        &output,
        vec![Step::new(
            Rule::ShuddhaAshuddha("unknown"),
            "नजिकका एकभन्दा बढी शब्द सम्भव छन्; सन्दर्भअनुसार छान्नुहोस्",
            input,
            &output,
        )],
    );
    Some(correction.with_metadata(
        SPEC_COMPETING_SPELLING.category,
        SPEC_COMPETING_SPELLING.kind,
    ))
}

/// Letters that `closer_headword` can replace.
fn is_replaceable(c: char) -> bool {
    c == 'न'
        || VOWEL_LENGTH_PAIRS
            .iter()
            .any(|&(short, long)| c == short || c == long)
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
