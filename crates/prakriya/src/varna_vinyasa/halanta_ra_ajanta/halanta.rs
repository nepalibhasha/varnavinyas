use crate::model::prakriya::Prakriya;
use crate::model::rule::Rule;
use crate::model::rule_spec::{DiagnosticKind, RuleCategory, RuleSpec};
use crate::model::step::Step;
use varnavinyas_kosha::kosha;
use varnavinyas_kosha::part_of_speech::is_noun;
use varnavinyas_shabda::{Origin, classify};

pub const SPEC_HALANTA: RuleSpec = RuleSpec {
    id: "ortho-halanta",
    category: RuleCategory::Halanta,
    kind: DiagnosticKind::Error,
    priority: 330,
    citation: Rule::VarnaVinyasNiyam("3(ङ)"),
    examples: &[("बुद्धिमान", "बुद्धिमान्"), ("श्रीमान", "श्रीमान्")],
};

const FORCE_SUFFIX_EXAMPLES: &[&str] = &[
    "बुद्धिमान",
    "श्रीमान",
    "बलवान",
    "गुणवान",
    "भगवान",
    "विद्वान",
    "गुरुवत",
    "मित्रवत",
];

// -----------------------------------------------------------------------------
// 3(ङ) हलन्त लेख्नुपर्ने रूप
// Implemented subrules:
// - 3(ङ)-1
// - 3(ङ)-2
// - 3(ङ)-3
// - 3(ङ)-4
// - conservative lexicon-backed tatsam padanta halanta restoration
// -----------------------------------------------------------------------------
pub(super) fn rule_halanta_required(input: &str) -> Option<Prakriya> {
    let lex = kosha();

    // 3(ङ)-1 describes dhatu notation. The orchestrator preserves forms
    // that can also be imperatives and supplies a contextual explanation.

    const VERB_SUFFIXES: &[(&str, &str, &str)] = &[
        ("छस", "छस्", "3(ङ)-2"),
        ("छन", "छन्", "3(ङ)-3"),
        ("इस", "इस्", "3(ङ)-2"),
        ("नन", "नन्", "3(ङ)-3"),
    ];
    for (wrong_suffix, correct_suffix, rule_citation) in VERB_SUFFIXES {
        if let Some(stem) = input.strip_suffix(wrong_suffix) {
            // A nonempty lexical noun is not a finite verb merely because its
            // last syllables resemble छन् (छनछन). Preserve bare छन -> छन्.
            if !stem.is_empty() && lex.lookup(input).is_some_and(|entry| is_noun(entry.pos)) {
                continue;
            }
            // नन alone also ends nouns such as गजानन and प्रजनन.
            // The negative plural verb ending is दैनन (गर्दैनन → गर्दैनन्).
            if *wrong_suffix == "नन" && !input.ends_with("दैनन") {
                continue;
            }
            if *wrong_suffix == "इस" && !(stem.ends_with('ग') || stem.ends_with('आ')) {
                continue;
            }
            let output = format!("{}{}", stem, correct_suffix);
            return Some(Prakriya::corrected(
                input,
                &output,
                vec![Step::new(
                    Rule::VarnaVinyasNiyam(rule_citation),
                    format!("क्रियापदमा हलन्त: {} -> {}", wrong_suffix, correct_suffix),
                    input,
                    &output,
                )],
            ));
        }
    }

    let suffixes = [
        ("मान", "मान्", "3(ङ)-मान्"),
        ("वान", "वान्", "3(ङ)-वान्"),
        ("वत", "वत्", "3(ङ)-वत्"),
    ];
    for (wrong_suffix, correct_suffix, rule_citation) in suffixes {
        if let Some(stem) = input.strip_suffix(wrong_suffix) {
            let output = format!("{}{}", stem, correct_suffix);
            let force = FORCE_SUFFIX_EXAMPLES.contains(&input);
            if lex.contains(input) && !force {
                continue;
            }
            if !lex.contains(&output) && !force {
                continue;
            }
            return Some(Prakriya::corrected(
                input,
                &output,
                vec![Step::new(
                    Rule::VarnaVinyasNiyam(rule_citation),
                    format!(
                        "तत्सम प्रत्ययमा हलन्त हुन्छ: {} -> {}",
                        wrong_suffix, correct_suffix
                    ),
                    input,
                    &output,
                )],
            ));
        }
    }

    // Conservative lexicon-backed fallback for tatsam words whose only issue is
    // a missing padanta halanta, e.g. जगत -> जगत्. This avoids weak edit-distance
    // suggestions like जगत -> जग while keeping the rule systematic: we only fire
    // when the exact halanta-restored form is attested and tatsam.
    if !input.ends_with('्') {
        const HALANTA_UTF8: &[u8] = "्".as_bytes();
        let needed = input.len() + HALANTA_UTF8.len();
        let mut stack = [0u8; 128];
        let mut owned = String::new();
        let output: &str = if needed <= stack.len() {
            stack[..input.len()].copy_from_slice(input.as_bytes());
            stack[input.len()..needed].copy_from_slice(HALANTA_UTF8);
            std::str::from_utf8(&stack[..needed]).expect("valid utf8")
        } else {
            owned.reserve(needed);
            owned.push_str(input);
            owned.push('्');
            owned.as_str()
        };
        if lex.contains(output)
            && matches!(classify(output), Origin::Tatsam)
            && (!lex.contains(input) || lex.lookup(input).is_none())
        {
            return Some(Prakriya::corrected(
                input,
                output,
                vec![Step::new(
                    Rule::VarnaVinyasNiyam("3(ङ)-पदान्त"),
                    "तत्सम शब्दको पदान्त हलन्त कायम राखिन्छ",
                    input,
                    output,
                )],
            ));
        }
    }
    None
}
