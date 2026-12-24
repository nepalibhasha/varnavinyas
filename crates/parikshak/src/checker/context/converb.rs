//! Bounded converb constructions, not general noun/verb disambiguation.
use std::sync::LazyLock;

use varnavinyas_kosha::{kosha, part_of_speech};

use super::{
    ContextCandidate, ContextRoleHint, DiagnosticCategory, DiagnosticKind, Rule, SentenceSpan,
};
use crate::{DiagnosticEvidence, tokenizer::AnalyzedToken};

const DATA: &str = include_str!("../../../../../data/rule_inventories/context_converbs.tsv");
const SOURCE: &str = "PS-Saisanik-ह्रस्वदीर्घ-(भ)";
static ENTRIES: LazyLock<Vec<Entry<'static>>> = LazyLock::new(|| parse_inventory(DATA));

struct Entry<'a> {
    short: &'a str,
    long: &'a str,
    infinitive: &'a str,
    left: Vec<Vec<&'a str>>,
    right: Vec<Vec<&'a str>>,
    right_infinitives: Vec<&'a str>,
    object_lemmas: Vec<&'a str>,
    kind: DiagnosticKind,
}

fn parse_inventory(data: &str) -> Vec<Entry<'_>> {
    let mut entries: Vec<Entry<'_>> = Vec::new();
    for (line_number, f) in varnavinyas_types::parse_reviewed_tsv_rows::<10>(
        data,
        "short\tlong\tinfinitive\tleft_contexts\tright_contexts\tright_infinitives\tobject_lemmas\tkind\tsource\treview_status",
    ) {
        assert!(
            f.iter().all(|field| !field.is_empty()),
            "missing field on line {line_number}"
        );
        assert!(
            f[8].split(';').any(|source| source == SOURCE),
            "missing rule source on line {line_number}"
        );
        let stem = f[0]
            .strip_suffix('ि')
            .or_else(|| f[0].strip_suffix('इ'))
            .expect("short final i");
        let expected = format!("{stem}{}", if f[0].ends_with('ि') { "ी" } else { "ई" });
        assert_eq!(f[1], expected, "not a final-i pair on line {line_number}");
        assert!(
            f[2].ends_with("नु"),
            "not an infinitive on line {line_number}"
        );
        assert!(
            !entries.iter().any(|entry| entry.short == f[0]),
            "duplicate converb on line {line_number}"
        );
        let line = f[0];
        entries.push(Entry {
            short: f[0],
            long: f[1],
            infinitive: f[2],
            left: parse_phrases(f[3]),
            right: parse_phrases(f[4]),
            right_infinitives: if f[5] == "-" {
                Vec::new()
            } else {
                f[5].split('|')
                    .inspect(|lemma| {
                        assert!(
                            lemma.ends_with("ाउनु"),
                            "unsupported right verb family: {line}"
                        );
                    })
                    .collect()
            },
            object_lemmas: if f[6] == "-" {
                Vec::new()
            } else {
                f[6].split('|')
                    .inspect(|lemma| {
                        assert!(
                            f[8].split(';')
                                .any(|source| source == format!("Brihat:{lemma}")
                                    || source == format!("Pragya:{lemma}")),
                            "missing object noun provenance: {line}"
                        );
                    })
                    .collect()
            },
            kind: match f[7] {
                "error" => DiagnosticKind::Error,
                "ambiguous" => DiagnosticKind::Ambiguous,
                _ => panic!("unknown converb kind: {line}"),
            },
        });
    }
    entries
}

fn parse_phrases(field: &str) -> Vec<Vec<&str>> {
    field
        .split('|')
        .map(|phrase| {
            let words: Vec<_> = phrase.split(' ').collect();
            assert!(
                words.len() <= 3 && words.iter().all(|word| !word.is_empty()),
                "invalid frame: {field}"
            );
            words
        })
        .collect()
}

/// Match contiguous tokens only. Every intervening source character must be
/// horizontal whitespace: clauses, quotations, sense numbers and line breaks
/// must never supply evidence for a neighboring construction.
fn phrase_matches(text: &str, tokens: &[AnalyzedToken], start: usize, words: &[&str]) -> bool {
    let Some(slice) = tokens.get(start..start + words.len()) else {
        return false;
    };
    slice
        .iter()
        .zip(words)
        .all(|(token, word)| token.surface() == *word)
        && slice
            .windows(2)
            .all(|pair| horizontal_gap(text, &pair[0], &pair[1]))
}

fn horizontal_gap(text: &str, left: &AnalyzedToken, right: &AnalyzedToken) -> bool {
    let gap = &text[left.end..right.start];
    !gap.is_empty()
        && gap.chars().all(|ch| {
            matches!(
                ch,
                ' ' | '\t' | '\u{a0}' | '\u{1680}' | '\u{2000}'
                    ..='\u{200a}' | '\u{202f}' | '\u{205f}' | '\u{3000}'
            )
        })
}

/// A reviewed object noun may carry plural and/or accusative/dative लाई.
/// Genitives and other case/particle stacks do not establish this reading.
/// Inventory noun evidence also covers entries with missing dictionary POS;
/// lexical membership alone is never used to assign an arbitrary noun role.
fn inflected_object_matches(surface: &str, entry: &Entry<'_>) -> bool {
    use varnavinyas_shabda::{AffixKind, analyze_affixes};

    if !entry
        .object_lemmas
        .iter()
        .any(|lemma| surface.starts_with(lemma))
    {
        return false;
    }
    analyze_affixes(surface).iter().any(|analysis| {
        if !analysis.prefixes.is_empty()
            || analysis.root != analysis.stem
            || !entry.object_lemmas.contains(&analysis.stem.as_str())
            || !kosha().is_correction_target(&analysis.stem)
        {
            return false;
        }
        let is_plural = |suffix: &varnavinyas_shabda::AffixSegment| {
            suffix.kind == AffixKind::PluralMarker && suffix.text == "हरू"
        };
        let is_object_case = |suffix: &varnavinyas_shabda::AffixSegment| {
            suffix.kind == AffixKind::CaseMarker && suffix.text == "लाई"
        };
        match analysis.suffix_segments.as_slice() {
            [suffix] => is_plural(suffix) || is_object_case(suffix),
            [plural, case] => is_plural(plural) && is_object_case(case),
            _ => false,
        }
    })
}

pub(super) fn candidates(
    text: &str,
    tokens: &[AnalyzedToken],
    sentence: SentenceSpan,
) -> Vec<ContextCandidate> {
    let lex = kosha();
    let mut out = Vec::new();
    for idx in sentence.start_token..sentence.end_token {
        if tokens[idx].suffix.is_none()
            && !matches!(tokens[idx].stem.chars().next_back(), Some('ि' | 'इ'))
        {
            continue;
        }
        let Some(entry) = ENTRIES.iter().find(|entry| tokens[idx].eq_str(entry.short)) else {
            continue;
        };
        // An attested spelling alone cannot establish either a verb reading or
        // a safe replacement. Require independent lexical evidence for both.
        if !lex.is_correction_target(entry.long)
            || !lex.is_correction_target(entry.infinitive)
            || !lex
                .lookup(entry.infinitive)
                .is_some_and(|word| part_of_speech::is_verb(word.pos))
        {
            continue;
        }
        let left_match = entry.left.iter().any(|words| {
            idx.checked_sub(words.len()).is_some_and(|start| {
                start >= sentence.start_token
                    && phrase_matches(text, tokens, start, words)
                    && horizontal_gap(text, &tokens[idx - 1], &tokens[idx])
            })
        }) || idx > sentence.start_token
            && horizontal_gap(text, &tokens[idx - 1], &tokens[idx])
            && inflected_object_matches(&tokens[idx - 1].surface(), entry);
        let right_match = entry.right.iter().any(|words| {
            idx + 1 + words.len() <= sentence.end_token
                && phrase_matches(text, tokens, idx + 1, words)
                && horizontal_gap(text, &tokens[idx], &tokens[idx + 1])
        }) || tokens.get(idx + 1).is_some_and(|next| {
            idx + 1 < sentence.end_token
                && horizontal_gap(text, &tokens[idx], next)
                && entry.right_infinitives.iter().any(|infinitive| {
                    varnavinyas_vyakaran::verb_evidence::form_for_infinitive(
                        &next.surface(),
                        infinitive,
                    )
                    .is_some()
                })
        });
        if !left_match || !right_match {
            continue;
        }
        let span = tokens[idx].span();
        let ambiguous = entry.kind == DiagnosticKind::Ambiguous;
        let explanation = if ambiguous {
            format!(
                "शैक्षणिक व्याकरण (भ): यहाँ '{}' को एर-अर्थक क्रिया प्रयोग भएको हो भने '{}' लेखिन्छ। '{}' को नाम वा अव्यय अर्थमा ह्रस्व नै सही हुन्छ; अभिप्राय हेरेर मात्र सुधार गर्नुहोस्",
                entry.infinitive, entry.long, entry.short
            )
        } else {
            format!(
                "शैक्षणिक व्याकरण (भ): यस क्रिया-निर्माणमा '{}' को एर-अर्थक रूप '{}' हुन्छ; नाम वा क्रियाविशेषणका रूपमा '{}' छुट्टै मान्य छ",
                entry.infinitive, entry.long, entry.short
            )
        };
        out.push(ContextCandidate {
            span,
            incorrect: text[span.0..span.1].to_owned(),
            correction: entry.long.to_owned(),
            rule: Rule::VarnaVinyasNiyam("PS-Saisanik-ह्रस्वदीर्घ-(भ)-context-कृदन्त"),
            explanation,
            category: DiagnosticCategory::HrasvaDirgha,
            kind: entry.kind,
            confidence: if ambiguous { 0.72 } else { 0.90 },
            role_hint: ContextRoleHint::Converb,
            evidence: if ambiguous {
                DiagnosticEvidence::Heuristic
            } else {
                DiagnosticEvidence::CuratedInventory
            },
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inventory_has_independent_verb_and_replacement_evidence() {
        for entry in parse_inventory(DATA) {
            assert!(kosha().contains(entry.short));
            assert!(kosha().is_correction_target(entry.long));
            assert!(part_of_speech::is_verb(
                kosha().lookup(entry.infinitive).unwrap().pos
            ));
            for lemma in entry.right_infinitives {
                assert!(
                    varnavinyas_vyakaran::verb_evidence::form_for_infinitive(lemma, lemma)
                        .is_some()
                );
            }
            for lemma in entry.object_lemmas {
                assert!(kosha().is_correction_target(lemma));
                let pos = kosha().lookup(lemma).unwrap().pos;
                assert!(
                    pos.is_empty() || part_of_speech::is_noun(pos),
                    "{lemma}: {pos}"
                );
            }
        }
    }

    #[test]
    fn parser_rejects_unreviewed_or_malformed_frames() {
        for data in [
            DATA.replace("reviewed", "draft"),
            DATA.replace(SOURCE, "unknown"),
            DATA.replace("पारी", "पारु"),
            DATA.replace("पूरा|", "|"),
            DATA.replace("\terror\t", "\tautomatic\t"),
            DATA.replace("पठाउनु", "लेख्नु"),
            DATA.replace("Pragya:चिठी", "missing-noun-source"),
            format!("{DATA}{}\n", DATA.lines().nth(1).unwrap()),
        ] {
            assert!(std::panic::catch_unwind(|| parse_inventory(&data)).is_err());
        }
    }
}
