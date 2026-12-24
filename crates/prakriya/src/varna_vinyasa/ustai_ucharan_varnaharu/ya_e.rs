use crate::model::prakriya::Prakriya;
use crate::model::rule::Rule;
use crate::model::step::Step;
use varnavinyas_kosha::kosha;

// Academy 3(ग)(इ): first-letter ए<->य alternation with lexicon guard.
// -----------------------------------------------------------------------------
// 3(ग)(इ) 'ए' र 'य' को प्रयोग
// -----------------------------------------------------------------------------
pub fn rule_ya_e(input: &str) -> Option<Prakriya> {
    if !input.starts_with(['ए', 'य'])
        && !input.contains("ये")
        && !matches!(input, "तेहाँ" | "तेता" | "एहाँ")
    {
        return None;
    }
    let kosha = kosha();
    if kosha.is_rule_protected(input) {
        return None;
    }
    // 3(ग)(इ)-ए-2: participial endings occur inside a word, not just
    // at its first character. Require the exact canonical surface as evidence.
    for (wrong, right) in [("येर", "एर"), ("येको", "एको"), ("येका", "एका"), ("येकी", "एकी")]
    {
        if let Some(stem) = input.strip_suffix(wrong) {
            let output = format!("{stem}{right}");
            if !stem.is_empty() && kosha.is_correction_target(&output) {
                return Some(Prakriya::corrected(
                    input,
                    &output,
                    vec![Step::new(
                        Rule::VarnaVinyasNiyam("3(ग)(इ)-ए-2"),
                        "एर र एको/एका/एकी प्रत्यय लागेका कृदन्त शब्दमा ए प्रयोग हुन्छ",
                        input,
                        &output,
                    )],
                ));
            }
        }
    }
    // Source-listed pronoun derivatives retain य even within the initial cluster.
    for (wrong, right) in [("तेहाँ", "त्यहाँ"), ("तेता", "त्यता"), ("एहाँ", "यहाँ")]
    {
        if input == wrong && kosha.is_correction_target(right) {
            return Some(Prakriya::corrected(
                input,
                right,
                vec![Step::new(
                    Rule::VarnaVinyasNiyam("3(ग)(इ)-य-1"),
                    "सर्वनाम र सर्वनामबाट बनेका शब्दमा य प्रयोग हुन्छ",
                    input,
                    right,
                )],
            ));
        }
    }
    // The specific source-backed rules above can override an attested alias.
    // A generic initial-letter swap cannot establish that an attested input
    // shares the candidate's meaning (e.g. abbreviation एम versus deity यम).
    if kosha.contains(input) {
        return None;
    }
    let chars: Vec<char> = input.chars().collect();
    if chars.is_empty() {
        return None;
    }
    let swap_char = match chars[0] {
        'ए' => 'य',
        'य' => 'ए',
        _ => return None,
    };
    let mut swapped = chars;
    swapped[0] = swap_char;
    let candidate: String = swapped.into_iter().collect();
    if kosha.is_correction_target(&candidate) {
        let citation = if input.starts_with('य') {
            // य -> ए correction path.
            if candidate.ends_with("एँ")
                || candidate.ends_with("ए")
                || candidate.ends_with("एछ")
                || candidate.ends_with("एछौ")
                || candidate.ends_with("एछु")
            {
                "3(ग)(इ)-ए-1"
            } else if candidate.contains("एर")
                || candidate.contains("एको")
                || candidate.contains("एका")
                || candidate.contains("एकी")
            {
                "3(ग)(इ)-ए-2"
            } else if candidate.starts_with("एक") || candidate.starts_with("एघार") {
                "3(ग)(इ)-ए-5"
            } else {
                "3(ग)(इ)-ए-6"
            }
        } else {
            // ए -> य correction path.
            if candidate.starts_with("यो")
                || candidate.starts_with("यो ")
                || candidate.starts_with("यत")
                || candidate.starts_with("यह")
                || candidate.starts_with("त्यो")
            {
                "3(ग)(इ)-य-1"
            } else if candidate.ends_with("यौ")
                || candidate.ends_with("यो")
                || candidate.ends_with("यौँ")
            {
                "3(ग)(इ)-य-2"
            } else if candidate.ends_with("िया")
                || candidate.ends_with("ैया")
                || candidate.ends_with("्यौली")
                || candidate.ends_with("्याइँ")
            {
                "3(ग)(इ)-य-3"
            } else if candidate.starts_with("यज्ञ")
                || candidate.starts_with("यक्ष")
                || candidate.starts_with("यथ")
                || candidate.starts_with("यति")
            {
                "3(ग)(इ)-य-4"
            } else {
                "3(ग)(इ)-य-5"
            }
        };
        return Some(Prakriya::corrected(
            input,
            &candidate,
            vec![Step::new(
                Rule::VarnaVinyasNiyam(citation),
                "ए/य भेद: शब्दादिमा ए र य फरक हुन्छ",
                input,
                &candidate,
            )],
        ));
    }
    None
}
