use unicode_normalization::UnicodeNormalization;

/// Normalize Devanagari text to a canonical form (NFC).
///
/// - Applies Unicode NFC normalization
/// - Standardizes visually identical sequences
///
/// Invariant: `normalize(normalize(s)) == normalize(s)` (idempotent)
pub fn normalize(text: &str) -> String {
    text.nfc().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_already_nfc() {
        let text = "नमस्ते";
        assert_eq!(normalize(text), text);
    }

    #[test]
    fn test_idempotence() {
        let text = "काठमाडौं नेपाल";
        let once = normalize(text);
        let twice = normalize(&once);
        assert_eq!(once, twice);
    }

    #[test]
    fn test_empty() {
        assert_eq!(normalize(""), "");
    }

    #[test]
    fn test_ascii_passthrough() {
        assert_eq!(normalize("hello"), "hello");
    }
}

#[cfg(test)]
mod proptests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn normalize_idempotent(s in "[\\u{0900}-\\u{097F}]{0,50}") {
            let once = normalize(&s);
            let twice = normalize(&once);
            prop_assert_eq!(&once, &twice);
        }
    }
}

/// Remove Devanagari consonant shaping controls for lexical comparison only.
///
/// ZWJ/ZWNJ after consonant+virama select glyph forms; they are retained in
/// source text and must not become spelling corrections by themselves.
/// See https://www.unicode.org/versions/Unicode17.0.0/core-spec/chapter-12/
/// This is deliberately separate from NFC normalization and preserves controls
/// outside a Devanagari virama sequence (including emoji and other scripts).
pub fn orthographic_lookup_form(text: &str) -> std::borrow::Cow<'_, str> {
    use std::borrow::Cow;
    if !text.contains(['\u{200c}', '\u{200d}']) {
        return Cow::Borrowed(text);
    }
    let mut output: Option<String> = None;
    let mut previous = None;
    let mut before_previous = None;
    for (offset, ch) in text.char_indices() {
        let next = text[offset + ch.len_utf8()..].chars().next();
        let shaping_control = matches!(ch, '\u{200c}' | '\u{200d}')
            && previous == Some('्')
            && before_previous.is_some_and(crate::is_vyanjan)
            && next.is_none_or(crate::is_vyanjan);
        if shaping_control {
            output.get_or_insert_with(|| text[..offset].to_string());
        } else if let Some(output) = &mut output {
            output.push(ch);
        }
        before_previous = previous;
        previous = Some(ch);
    }
    output.map_or(Cow::Borrowed(text), Cow::Owned)
}

/// Put the writer's shaping controls back into a correction that was derived
/// from [`orthographic_lookup_form`].
///
/// A control returns only where its consonant+virama survived the correction
/// and still precedes a consonant (or still ends the word). A control whose
/// position was rewritten is dropped. No control is ever invented.
pub fn restore_shaping_controls(source: &str, correction: &str) -> String {
    let std::borrow::Cow::Owned(lookup) = orthographic_lookup_form(source) else {
        return correction.to_string();
    };
    let from: Vec<char> = lookup.chars().collect();
    let to: Vec<char> = correction.chars().collect();
    let kept = align(&from, &to);

    // (index in `from` that the control precedes, control)
    let mut controls = Vec::new();
    let mut at = 0;
    for ch in source.chars() {
        if from.get(at) == Some(&ch) {
            at += 1;
        } else {
            controls.push((at, ch));
        }
    }

    let mut insert = vec![None; to.len() + 1];
    for (at, control) in controls {
        let (Some(consonant), Some(virama)) = (kept[at - 2], kept[at - 1]) else {
            continue;
        };
        let next_ok = match to.get(virama + 1) {
            Some(&next) => crate::is_vyanjan(next),
            None => at == from.len(),
        };
        if virama == consonant + 1 && next_ok {
            insert[virama + 1] = Some(control);
        }
    }

    let mut output = String::with_capacity(source.len() + correction.len());
    for (i, slot) in insert.iter().enumerate() {
        output.extend(*slot);
        output.extend(to.get(i));
    }
    output
}

/// For each `from` character, the `to` position it survives at (longest common
/// subsequence, after trimming the shared prefix and suffix).
///
/// The comparison is quadratic, so a changed region longer than any real word
/// is treated as fully rewritten.
fn align(from: &[char], to: &[char]) -> Vec<Option<usize>> {
    let prefix = from.iter().zip(to).take_while(|(a, b)| a == b).count();
    let suffix = from[prefix..]
        .iter()
        .rev()
        .zip(to[prefix..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    const MAX_REGION_CHARS: usize = 128;
    let (a, b) = (
        &from[prefix..from.len() - suffix],
        &to[prefix..to.len() - suffix],
    );

    let mut kept: Vec<Option<usize>> = (0..prefix).map(Some).collect();
    if a.len().max(b.len()) > MAX_REGION_CHARS {
        kept.resize(prefix + a.len(), None);
        kept.extend((to.len() - suffix..to.len()).map(Some));
        return kept;
    }

    let mut lcs = vec![vec![0u16; b.len() + 1]; a.len() + 1];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            lcs[i][j] = if a[i] == b[j] {
                lcs[i + 1][j + 1] + 1
            } else {
                lcs[i + 1][j].max(lcs[i][j + 1])
            };
        }
    }

    let mut j = 0;
    for (i, ch) in a.iter().enumerate() {
        while j < b.len() && b[j] != *ch && lcs[i][j + 1] >= lcs[i + 1][j] {
            j += 1;
        }
        if j < b.len() && b[j] == *ch {
            kept.push(Some(prefix + j));
            j += 1;
        } else {
            kept.push(None);
        }
    }
    kept.extend((to.len() - suffix..to.len()).map(Some));
    kept
}

#[cfg(test)]
mod lookup_tests {
    use super::{orthographic_lookup_form, restore_shaping_controls};
    use std::borrow::Cow;

    #[test]
    fn lookup_controls_are_limited_to_devanagari_virama_sequences() {
        for (input, expected) in [
            ("पुर्‍याउने", "पुर्याउने"),
            ("जगत्‌का", "जगत्का"),
            ("शक्‌ति", "शक्ति"),
            ("जगत्‍", "जगत्"),
        ] {
            assert_eq!(orthographic_lookup_form(input), expected);
            assert_eq!(
                orthographic_lookup_form(&orthographic_lookup_form(input)),
                expected
            );
        }
        for input in ["नमस्ते", "घर‍", "क‍्ष", "क्‍‍ष", "👩‍💻", "ر‌و", "abc‍"]
        {
            assert!(
                matches!(orthographic_lookup_form(input), Cow::Borrowed(value) if value == input),
                "{input}"
            );
        }
    }

    #[test]
    fn restores_controls_only_where_the_cluster_survives() {
        for control in ['\u{200c}', '\u{200d}'] {
            // `J` marks the control's position.
            for (source, correction, expected) in [
                // Changes before, after, and on both sides of the control.
                ("विद्वत्Jपरिषदको", "विद्वत्परिषद्को", "विद्वत्Jपरिषद्को"),
                ("बिद्वत्Jपरिषद्", "विद्वत्परिषद्", "विद्वत्Jपरिषद्"),
                ("बिद्वत्Jपरिषदको", "विद्वत्परिषद्को", "विद्वत्Jपरिषद्को"),
                // Several controls, and one that ends the word.
                ("विद्Jवत्Jपरिषदको", "विद्वत्परिषद्को", "विद्Jवत्Jपरिषद्को"),
                ("बिद्वान्J", "विद्वान्", "विद्वान्J"),
                // The consonant or halanta carrying the control was rewritten.
                ("झण्Jडा", "झन्डा", "झन्डा"),
                ("पुनर्Jस्थापना", "पुनःस्थापना", "पुनःस्थापना"),
                ("क्Jरिति", "कृति", "कृति"),
                // Nothing to restore.
                ("राजनैतिक", "राजनीतिक", "राजनीतिक"),
            ] {
                let mark = |text: &str| text.replace('J', &control.to_string());
                assert_eq!(
                    restore_shaping_controls(&mark(source), correction),
                    mark(expected),
                    "{source}"
                );
            }
        }
    }

    #[test]
    fn restoring_onto_the_lookup_form_returns_the_source() {
        for source in ["गर्\u{200d}यो", "विद्\u{200c}वत्\u{200d}परिषद्", "जगत्\u{200c}"]
        {
            assert_eq!(
                restore_shaping_controls(source, &orthographic_lookup_form(source)),
                source
            );
        }
    }

    #[test]
    fn very_long_rewrites_keep_controls_outside_the_changed_region() {
        let source = format!("गर्\u{200d}यो{}", "क".repeat(5_000));
        let correction = format!("गर्यो{}", "ख".repeat(5_000));
        assert_eq!(
            restore_shaping_controls(&source, &correction),
            format!("गर्\u{200d}यो{}", "ख".repeat(5_000))
        );
    }
}
