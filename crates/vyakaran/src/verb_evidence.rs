//! Lexically supported readings for a bounded, regular verb family.
//!
//! A reading is morphological evidence, not a decision about a word's role
//! in its sentence. It must not by itself establish an orthographic error.
use std::sync::LazyLock;

use varnavinyas_kosha::{kosha, part_of_speech};

const DATA: &str = include_str!("../../../data/rule_inventories/regular_aaunu_verb_forms.tsv");
static ENDINGS: LazyLock<Vec<Ending<'static>>> = LazyLock::new(|| parse_endings(DATA));

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerbForm {
    Finite,
    Participle,
    Infinitive,
    Converb,
    /// PS (म): a command keeps its final ऊ long (खाऊ, देखाऊ).
    Imperative,
}

struct Ending<'a> {
    suffix: &'a str,
    form: VerbForm,
}

fn parse_endings(data: &str) -> Vec<Ending<'_>> {
    let mut out: Vec<Ending<'_>> = Vec::new();
    for (line_number, [suffix, form_code, source, _status]) in
        varnavinyas_types::parse_reviewed_tsv_rows::<4>(data, "ending\tform\tsource\treview_status")
    {
        assert!(
            !suffix.is_empty() && !form_code.is_empty(),
            "missing verb evidence on line {line_number}"
        );
        assert!(
            source
                .split(';')
                .any(|entry_source| entry_source == "reviewed-regular-aaunu"),
            "wrong verb family on line {line_number}: {source}"
        );
        assert!(
            suffix.starts_with('ा'),
            "not an आउनु ending on line {line_number}: {suffix}"
        );
        assert!(
            !out.iter().any(|ending| ending.suffix == suffix),
            "duplicate verb ending on line {line_number}: {suffix}"
        );
        let form = match form_code {
            "finite" => VerbForm::Finite,
            "participle" => VerbForm::Participle,
            "infinitive" => VerbForm::Infinitive,
            "converb" => VerbForm::Converb,
            _ => panic!("unknown verb form on line {line_number}: {form_code}"),
        };
        out.push(Ending { suffix, form });
    }
    out
}

/// Recognize reviewed inflections of a supplied, independently attested verb.
/// Currently supports regular आउनु verbs and one optional negative न prefix.
/// It does not infer irregular stems, gender agreement or a unique POS.
pub fn form_for_infinitive(surface: &str, infinitive: &str) -> Option<VerbForm> {
    let lex = kosha();
    if !lex.is_correction_target(infinitive)
        || !lex
            .lookup(infinitive)
            .is_some_and(|entry| part_of_speech::is_verb(entry.pos))
    {
        return None;
    }
    let stem = infinitive.strip_suffix("ाउनु")?;
    if stem.is_empty() {
        return None;
    }
    let positive = |word: &str| {
        let suffix = word.strip_prefix(stem)?;
        ENDINGS
            .iter()
            .find(|ending| ending.suffix == suffix)
            .map(|ending| ending.form)
    };
    positive(surface).or_else(|| surface.strip_prefix('न').and_then(positive))
}

/// Every dictionary verb that `surface` may be a reviewed form of, with one
/// optional negative न prefix. Covers the regular आउनु endings, commands in -ऊ
/// and infinitives.
#[cfg(feature = "sentence-evidence")]
pub(crate) fn readings(surface: &str) -> Vec<(&'static str, VerbForm)> {
    let lex = kosha();
    let mut out = Vec::new();
    for word in [Some(surface), surface.strip_prefix('न')]
        .into_iter()
        .flatten()
    {
        let regular = ENDINGS.iter().filter_map(|ending| {
            let stem = word.strip_suffix(ending.suffix)?;
            Some((format!("{stem}ाउनु"), ending.form))
        });
        let infinitive = word
            .ends_with("नु")
            .then(|| (word.to_owned(), VerbForm::Infinitive));
        for (lemma, form) in regular.chain(command_lemmas(word)).chain(infinitive) {
            let Some(entry) = lex
                .lookup(&lemma)
                .filter(|entry| part_of_speech::is_verb(entry.pos))
            else {
                continue;
            };
            if lex.is_correction_target(&lemma) && !out.contains(&(entry.word, form)) {
                out.push((entry.word, form));
            }
        }
    }
    out
}

/// Infinitives that a command in -ऊ may come from: देखाऊ from देखाउनु, and खाऊ
/// from खानु. Only a stem ending in a vowel takes ऊ, so पढऊ has none.
#[cfg(feature = "sentence-evidence")]
fn command_lemmas(word: &str) -> impl Iterator<Item = (String, VerbForm)> {
    use varnavinyas_akshar::{is_matra, is_svar};

    let stem = word.strip_suffix('ऊ').unwrap_or_default();
    let last = stem.chars().next_back();
    let vowel = last.is_some_and(|ch| is_matra(ch) || is_svar(ch));
    let long_a = matches!(last, Some('ा' | 'आ'));
    [("उनु", vowel), ("नु", long_a)]
        .into_iter()
        .filter(|&(_, applies)| applies)
        .map(move |(ending, _)| (format!("{stem}{ending}"), VerbForm::Imperative))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regular_inflections_require_an_independent_verb_lemma() {
        for word in ["पठायो", "पठाइन्", "पठाइयो", "पठाएँ", "पठाउँछ", "पठाउनुभयो"]
        {
            assert_eq!(
                form_for_infinitive(word, "पठाउनु"),
                Some(VerbForm::Finite),
                "{word}"
            );
        }
        for word in ["पठाएको", "पठाउने", "पठाउँदै"] {
            assert_eq!(
                form_for_infinitive(word, "पठाउनु"),
                Some(VerbForm::Participle),
                "{word}"
            );
        }
        assert_eq!(
            form_for_infinitive("नपठाउने", "पठाउनु"),
            Some(VerbForm::Participle)
        );
        assert_eq!(
            form_for_infinitive("पठाएर", "पठाउनु"),
            Some(VerbForm::Converb)
        );
        assert_eq!(
            form_for_infinitive("पठाउनु", "पठाउनु"),
            Some(VerbForm::Infinitive)
        );
        assert_eq!(
            form_for_infinitive("लगाएको", "लगाउनु"),
            Some(VerbForm::Participle)
        );
        assert_eq!(
            form_for_infinitive("बनाउँछ", "बनाउनु"),
            Some(VerbForm::Finite)
        );
        for (word, lemma) in [
            ("कखगायो", "कखगाउनु"),
            ("पठतयो", "पठाउनु"),
            ("पठाइ", "पठाउनु"),
            ("पठाएकोको", "पठाउनु"),
            ("लेखायो", "लेख्नु"),
            ("पढाइ", "पढाइ"),
        ] {
            assert!(form_for_infinitive(word, lemma).is_none(), "{word}/{lemma}");
        }
    }

    #[test]
    fn malformed_or_unreviewed_endings_are_rejected() {
        for data in [
            DATA.replace("reviewed\n", "draft\n"),
            DATA.replace("reviewed-regular-aaunu", "unknown-family"),
            DATA.replace("finite\t", "unknown\t"),
            DATA.replace("ायो\t", "यो\t"),
            format!("{DATA}{}\n", DATA.lines().nth(1).unwrap()),
        ] {
            assert!(std::panic::catch_unwind(|| parse_endings(&data)).is_err());
        }
    }
}
