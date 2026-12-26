//! Spelling of `र्` + `य`: `र्‍य` (ZWJ, small stroke) or `र्य` (रेफ).
//!
//! Native words begin a syllable with the pair (`भर्‍याङ`, `गर्‍यो`), so the र
//! keeps its own shape. Sanskrit words close the previous syllable with it
//! (`सूर्य`). Spelling alone does not show which applies, so this module acts
//! only on dictionary evidence and leaves every other word unchanged.

use varnavinyas_kosha::{Kosha, kosha, origin_tag::OriginTag, part_of_speech::is_verb};

use super::halanta_joiner::{ENDINGS, HALANTA, ZWJ, ZWNJ};

pub(super) const RULE_CODE: &str = "ra-ya-ZWJ";
pub(super) const ADD_EXPLANATION: &str =
    "नेपाली मूलका शब्दमा र् र य एउटै अक्षरमा उच्चारण हुँदा शून्य-चौडाइ योजक (ZWJ, U+200D) राखेर र्‍य लेखिन्छ";
pub(super) const REMOVE_EXPLANATION: &str =
    "संस्कृत तत्सम शब्दमा र् अघिल्लो अक्षरसँग उच्चारण हुने भएकाले ZWJ नराखी रेफसहित र्य लेखिन्छ";

/// Reviewed words the dictionary lists only inside longer entries
/// (`कर्‍याङकर्‍याङ`).
const REVIEWED_STROKE_WORDS: &[&str] = &["कर्याङ"];

/// Return the supported spelling of `word`, or `None` when it is already
/// written that way or there is no evidence either way.
pub(super) fn supported_spelling(word: &str) -> Option<String> {
    if !word.contains("र्") || !word.contains('य') {
        return None;
    }
    let is_joiner = |c: char| c == ZWJ || c == ZWNJ;
    let plain: String = word.chars().filter(|&c| !is_joiner(c)).collect();
    let lex = kosha();
    let mut output = String::with_capacity(word.len() + ZWJ.len_utf8());
    let mut plain_len = 0;
    let mut rest = word;
    while let Some(ch) = rest.chars().next() {
        // A र that is itself part of a cluster (ट्र्याक) has no रेफ to replace.
        let in_cluster = plain[..plain_len].ends_with(HALANTA);
        if let Some(after) = rest.strip_prefix("र्").filter(|_| !in_cluster) {
            let ya = after.trim_start_matches(is_joiner);
            if ya.starts_with('य') {
                output.push_str("र्");
                match uses_stroke(&plain, plain_len, lex) {
                    Some(true) => output.push(ZWJ),
                    Some(false) => {}
                    None => output.push_str(&after[..after.len() - ya.len()]),
                }
                plain_len += "र्".len();
                rest = ya;
                continue;
            }
        }
        output.push(ch);
        if !is_joiner(ch) {
            plain_len += ch.len_utf8();
        }
        rest = &rest[ch.len_utf8()..];
    }
    (output != word).then_some(output)
}

/// Decide the spelling of the `र्य` at byte `site` of a word without joiners.
fn uses_stroke(word: &str, site: usize, lex: &Kosha) -> Option<bool> {
    let mut stem = word;
    loop {
        if let Some(stroke) = headword_uses_stroke(stem, lex) {
            return Some(stroke);
        }
        let shorter = ENDINGS
            .iter()
            .find_map(|ending| stem.strip_suffix(ending))
            .filter(|shorter| shorter.len() >= site + "र्य".len());
        match shorter {
            Some(shorter) => stem = shorter,
            None => break,
        }
    }
    is_native_verb_form(word, site, lex).then_some(true)
}

fn headword_uses_stroke(word: &str, lex: &Kosha) -> Option<bool> {
    if REVIEWED_STROKE_WORDS.contains(&word)
        || lex
            .shaped_headword(word)
            .is_some_and(|entry| entry.word.contains("र्\u{200d}य"))
    {
        return Some(true);
    }
    (lex.origin_of(word) == Some(OriginTag::Tatsam)).then_some(false)
}

/// `गर्यो`/`गर्यौँ` from `गर्नु`, and any form of a verb in `-र्याउनु`.
fn is_native_verb_form(word: &str, site: usize, lex: &Kosha) -> bool {
    let is_verb_headword = |infinitive: &str| {
        lex.lookup(infinitive)
            .is_some_and(|entry| is_verb(entry.pos))
    };
    let (before, tail) = (&word[..site], &word[site + "र्".len()..]);

    if matches!(tail, "यो" | "यौ" | "यौँ" | "यौं") {
        // An infinitive joins the auxiliary: जानु + पर्यो.
        let auxiliary = before
            .strip_suffix('प')
            .is_some_and(|main| main.ends_with("नु"));
        return auxiliary || is_verb_headword(&format!("{before}र्नु"));
    }

    let Some(ending) = tail.strip_prefix("या") else {
        return false;
    };
    let takes_verb_ending = ending.starts_with(['उ', 'ऊ', 'इ', 'ई', 'ए', 'ओ'])
        || matches!(ending, "यो" | "यौ" | "यौँ" | "यौं");
    takes_verb_ending
        && [Some(before), before.strip_prefix('न')]
            .into_iter()
            .flatten()
            .any(|root| {
                is_verb_headword(&format!("{root}र्याउनु"))
                    || is_verb_headword(&format!("{root}र्याइनु"))
            })
}
