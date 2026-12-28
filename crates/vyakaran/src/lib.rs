use thiserror::Error;

#[cfg(feature = "sentence-evidence")]
pub mod sentence;

#[cfg(feature = "verb-evidence")]
pub mod verb_evidence;

/// Error type for vyakaran operations.
#[derive(Debug, Error)]
pub enum VyakaranError {
    #[error("morphological analysis not implemented")]
    NotImplemented,
}

/// Grammatical gender (लिंग).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gender {
    /// Masculine (पुलिंग)
    Masculine,
    /// Feminine (स्त्रीलिंग)
    Feminine,
    /// Neutral (नपुंसक लिंग) - rare/historical in Nepali but structurally present
    Neuter,
}

/// Grammatical number (वचन).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Number {
    /// Singular (एकवचन)
    Singular,
    /// Plural (बहुवचन)
    Plural,
}

/// Grammatical case (कारक).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Case {
    /// Nominative (कर्ता)
    Nominative,
    /// Accusative (कर्म)
    Accusative,
    /// Instrumental (करण)
    Instrumental,
    /// Dative (सम्प्रदान)
    Dative,
    /// Ablative (अपादान)
    Ablative,
    /// Genitive (सम्बन्ध)
    Genitive,
    /// Locative (अधिकरण)
    Locative,
    /// Vocative (सम्बोधन)
    Vocative,
}

/// Grammatical person (पुरुष).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Person {
    /// First person (प्रथम पुरुष)
    First,
    /// Second person (द्वितीय पुरुष)
    Second,
    /// Third person (तृतीय पुरुष)
    Third,
}

/// Verb tense/aspect (काल/पक्ष).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tense {
    /// Present (वर्तमान)
    Present,
    /// Past (भूत)
    Past,
    /// Future (भविष्यत्)
    Future,
    /// Unknown/Other
    Unknown,
}

/// Grammatical features of a word.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Features {
    pub gender: Option<Gender>,
    pub number: Option<Number>,
    pub case: Option<Case>,
    pub tense: Option<Tense>,
    pub person: Option<Person>,
}

/// Morphological analysis result for a single word.
#[derive(Debug, Clone)]
pub struct MorphAnalysis {
    /// The dictionary form (lemma)
    pub lemma: String,
    /// Prefix, if detached
    pub prefix: Option<String>,
    /// Suffix/inflection, if detached
    pub suffix: Option<String>,
    /// Grammatical features
    pub features: Features,
}

/// Analyze a word into its morphological components.
pub trait MorphAnalyzer {
    fn analyze(&self, word: &str) -> Result<Vec<MorphAnalysis>, VyakaranError>;
}

/// Stub implementation for Phase 2.
pub struct StubAnalyzer;

impl MorphAnalyzer for StubAnalyzer {
    fn analyze(&self, _word: &str) -> Result<Vec<MorphAnalysis>, VyakaranError> {
        Err(VyakaranError::NotImplemented)
    }
}

/// Rule-based analyzer MVP implementation.
#[cfg(feature = "vyakaran-mvp")]
pub struct RuleBasedAnalyzer;

#[cfg(feature = "vyakaran-mvp")]
impl MorphAnalyzer for RuleBasedAnalyzer {
    fn analyze(&self, word: &str) -> Result<Vec<MorphAnalysis>, VyakaranError> {
        if word.is_empty() {
            return Ok(Vec::new());
        }

        let mut analyses = Vec::new();

        if let Some(analysis) = analyze_nominal(word) {
            analyses.push(analysis);
        }
        if let Some(analysis) = analyze_verbal(word) {
            analyses.push(analysis);
        }
        if let Some(analysis) = analyze_derivational(word) {
            analyses.push(analysis);
        }

        if analyses.is_empty() {
            analyses.push(MorphAnalysis {
                lemma: word.to_string(),
                prefix: None,
                suffix: None,
                features: Features::default(),
            });
        }

        Ok(analyses)
    }
}

#[cfg(feature = "vyakaran-mvp")]
pub fn transform_negative(word: &str) -> Option<String> {
    for &(pos, neg) in PRESENT_POS_TO_NEG_ENDINGS {
        if let Some(stem) = word.strip_suffix(pos) {
            if !stem.is_empty() {
                return Some(format!("{stem}{neg}"));
            }
        }
    }

    if let Some(stem) = word.strip_suffix("यो") {
        if !stem.is_empty() {
            return Some(format!("{stem}एन"));
        }
    }

    None
}

#[cfg(any(feature = "vyakaran-mvp", feature = "sentence-evidence"))]
const CASE_SUFFIXES: &[(&str, Case)] = &[
    ("द्वारा", Case::Instrumental),
    ("देखि", Case::Ablative),
    ("बाट", Case::Ablative),
    ("सँग", Case::Instrumental),
    ("लाई", Case::Dative),
    ("तिर", Case::Locative),
    ("का", Case::Genitive),
    ("की", Case::Genitive),
    ("को", Case::Genitive),
    ("ले", Case::Instrumental),
    ("मा", Case::Locative),
];

#[cfg(any(feature = "vyakaran-mvp", feature = "sentence-evidence"))]
const PLURAL_SUFFIXES: &[&str] = &["हरू", "हरु"];

#[cfg(feature = "vyakaran-mvp")]
const NONFINITE_VERB_ENDINGS: &[&str] = &["उन्जेल", "दै", "दा", "एर", "नु", "ई"];

#[cfg(feature = "vyakaran-mvp")]
const DERIVATIONAL_SUFFIXES: &[&str] = &["उन्जेल", "आत", "अट"];

#[cfg(feature = "vyakaran-mvp")]
const PRESENT_PERSON_ENDINGS: &[(&str, Person)] = &[
    ("छन्", Person::Third),
    ("छौं", Person::First),
    ("छु", Person::First),
    ("छौ", Person::Second),
    ("छ", Person::Third),
];

#[cfg(feature = "vyakaran-mvp")]
const PRESENT_POS_TO_NEG_ENDINGS: &[(&str, &str)] = &[
    ("छन्", "दैनन्"),
    ("छौं", "दैनौं"),
    ("छौ", "दैनौ"),
    ("छु", "दिन"),
    ("छ", "दैन"),
];

#[cfg(feature = "vyakaran-mvp")]
const PRESENT_NEGATIVE_ENDINGS: &[(&str, Person)] = &[
    ("दैनन्", Person::Third),
    ("दैनौं", Person::First),
    ("दैनौ", Person::Second),
    ("दिन", Person::First),
    ("दैन", Person::Third),
];

#[cfg(feature = "vyakaran-mvp")]
const FUTURE_PERSON_ENDINGS: &[(&str, Person)] = &[
    ("नेछन्", Person::Third),
    ("नेछौं", Person::First),
    ("नेछु", Person::First),
    ("नेछौ", Person::Second),
    ("नेछ", Person::Third),
];

#[cfg(feature = "vyakaran-mvp")]
const PAST_POSITIVE_ENDINGS: &[(&str, Person)] = &[
    ("यौ", Person::Second),
    ("एँ", Person::First),
    ("यो", Person::Third),
];

/// Strip at most one case marker and one plural. Leave absent features open.
#[cfg(any(feature = "vyakaran-mvp", feature = "sentence-evidence"))]
fn split_nominal_endings(word: &str) -> Option<(&str, bool, Option<Case>)> {
    let (base, case) = CASE_SUFFIXES
        .iter()
        .find_map(|&(suffix, case)| {
            word.strip_suffix(suffix)
                .filter(|stem| !stem.is_empty())
                .map(|stem| (stem, Some(case)))
        })
        .unwrap_or((word, None));
    let stem = PLURAL_SUFFIXES
        .iter()
        .find_map(|&plural| base.strip_suffix(plural).filter(|stem| !stem.is_empty()))
        .unwrap_or(base);
    (stem != word).then_some((stem, stem != base, case))
}

#[cfg(feature = "vyakaran-mvp")]
fn analyze_nominal(word: &str) -> Option<MorphAnalysis> {
    let (stem, plural, case) = split_nominal_endings(word)?;
    let features = Features {
        number: Some(if plural {
            Number::Plural
        } else {
            Number::Singular
        }),
        case: Some(case.unwrap_or(Case::Nominative)),
        ..Default::default()
    };
    Some(MorphAnalysis {
        lemma: nominal_lemma_from_stem(stem, features.case),
        prefix: None,
        suffix: Some(word[stem.len()..].to_string()),
        features,
    })
}

#[cfg(feature = "vyakaran-mvp")]
fn nominal_lemma_from_stem(stem: &str, case: Option<Case>) -> String {
    let lex = varnavinyas_kosha::kosha();

    // Oblique recovery: for case-marked forms, try stem ा -> lemma ो
    // when the ो form is lexically known.
    if case.is_some_and(|c| c != Case::Nominative) {
        if let Some(base) = stem.strip_suffix('ा') {
            let candidate = format!("{base}ो");
            if lex.contains(&candidate) {
                return candidate;
            }
        }
    }

    if lex.contains(stem) {
        return stem.to_string();
    }

    // Fallback to shabda decomposition root when direct lexicon lookup misses.
    varnavinyas_shabda::decompose(stem).root
}

#[cfg(feature = "vyakaran-mvp")]
fn is_nonfinite_verbal_stem(stem: &str) -> bool {
    NONFINITE_VERB_ENDINGS
        .iter()
        .any(|ending| stem.ends_with(ending) && stem.len() > ending.len())
}

#[cfg(feature = "vyakaran-mvp")]
fn detect_nonfinite_suffix(word: &str) -> Option<&'static str> {
    NONFINITE_VERB_ENDINGS
        .iter()
        .find(|ending| word.ends_with(*ending) && word.len() > ending.len())
        .copied()
}

#[cfg(feature = "vyakaran-mvp")]
fn analyze_derivational(word: &str) -> Option<MorphAnalysis> {
    for &sfx in DERIVATIONAL_SUFFIXES {
        if let Some(stem) = word.strip_suffix(sfx) {
            if !stem.is_empty() {
                return Some(MorphAnalysis {
                    lemma: stem.to_string(),
                    prefix: None,
                    suffix: Some(sfx.to_string()),
                    features: Features::default(),
                });
            }
        }
    }
    None
}

#[cfg(feature = "vyakaran-mvp")]
fn detect_present_person_suffix(word: &str) -> Option<(&'static str, Person)> {
    PRESENT_PERSON_ENDINGS
        .iter()
        .find(|(ending, _)| word.ends_with(*ending))
        .copied()
}

#[cfg(feature = "vyakaran-mvp")]
fn detect_future_person_suffix(word: &str) -> Option<(&'static str, Person)> {
    FUTURE_PERSON_ENDINGS
        .iter()
        .find(|(ending, _)| word.ends_with(*ending))
        .copied()
}

#[cfg(feature = "vyakaran-mvp")]
fn detect_past_positive_suffix(word: &str) -> Option<(&'static str, Person)> {
    PAST_POSITIVE_ENDINGS
        .iter()
        .find(|(ending, _)| word.ends_with(*ending))
        .copied()
}

#[cfg(feature = "vyakaran-mvp")]
fn analyze_verbal(word: &str) -> Option<MorphAnalysis> {
    // Na- prefix: non-finite negative forms (e.g., नगर्दा, नखाई).
    if let Some(stem) = word.strip_prefix("न") {
        if !stem.is_empty() {
            if let Some((ending, person)) = detect_future_person_suffix(stem) {
                return Some(MorphAnalysis {
                    lemma: stem.to_string(),
                    prefix: Some("न".to_string()),
                    suffix: Some(ending.to_string()),
                    features: Features {
                        tense: Some(Tense::Future),
                        person: Some(person),
                        ..Default::default()
                    },
                });
            }

            if let Some((ending, person)) = detect_present_person_suffix(stem) {
                return Some(MorphAnalysis {
                    lemma: stem.to_string(),
                    prefix: Some("न".to_string()),
                    suffix: Some(ending.to_string()),
                    features: Features {
                        tense: Some(Tense::Present),
                        person: Some(person),
                        ..Default::default()
                    },
                });
            }

            if is_nonfinite_verbal_stem(stem) {
                return Some(MorphAnalysis {
                    lemma: stem.to_string(),
                    prefix: Some("न".to_string()),
                    suffix: None,
                    features: Features {
                        tense: Some(Tense::Unknown),
                        ..Default::default()
                    },
                });
            }
        }
    }

    // Non-finite verbal cues (including -उन्जेल).
    if let Some(ending) = detect_nonfinite_suffix(word) {
        return Some(MorphAnalysis {
            lemma: word.to_string(),
            prefix: None,
            suffix: Some(ending.to_string()),
            features: Features {
                tense: Some(Tense::Unknown),
                ..Default::default()
            },
        });
    }

    // Infinitive: -नु
    if let Some(stem) = word.strip_suffix("नु") {
        if !stem.is_empty() {
            return Some(MorphAnalysis {
                lemma: word.to_string(),
                prefix: None,
                suffix: Some("नु".to_string()),
                features: Features {
                    tense: Some(Tense::Unknown),
                    ..Default::default()
                },
            });
        }
    }

    // Progressive markers: ...दै + present ending.
    for &(ending, person) in PRESENT_PERSON_ENDINGS {
        if word.ends_with(ending) && word.contains("दै") {
            return Some(MorphAnalysis {
                lemma: word.to_string(),
                prefix: None,
                suffix: Some(ending.to_string()),
                features: Features {
                    tense: Some(Tense::Present),
                    person: Some(person),
                    ..Default::default()
                },
            });
        }
    }

    // Finite future markers: ...ने + person ending.
    if let Some((ending, person)) = detect_future_person_suffix(word) {
        return Some(MorphAnalysis {
            lemma: word.to_string(),
            prefix: None,
            suffix: Some(ending.to_string()),
            features: Features {
                tense: Some(Tense::Future),
                person: Some(person),
                ..Default::default()
            },
        });
    }

    // Simple present negative cues.
    for &(ending, person) in PRESENT_NEGATIVE_ENDINGS {
        if word.ends_with(ending) {
            return Some(MorphAnalysis {
                lemma: word.to_string(),
                prefix: None,
                suffix: Some(ending.to_string()),
                features: Features {
                    tense: Some(Tense::Present),
                    person: Some(person),
                    ..Default::default()
                },
            });
        }
    }

    if word.ends_with("छैन") {
        return Some(MorphAnalysis {
            lemma: word.to_string(),
            prefix: None,
            suffix: Some("छैन".to_string()),
            features: Features {
                tense: Some(Tense::Present),
                ..Default::default()
            },
        });
    }

    // Simple past negative cue.
    if word.ends_with("एन") {
        return Some(MorphAnalysis {
            lemma: word.to_string(),
            prefix: None,
            suffix: Some("एन".to_string()),
            features: Features {
                tense: Some(Tense::Past),
                ..Default::default()
            },
        });
    }

    // Finite past positive cues (starter coverage).
    if let Some((ending, person)) = detect_past_positive_suffix(word) {
        return Some(MorphAnalysis {
            lemma: word.to_string(),
            prefix: None,
            suffix: Some(ending.to_string()),
            features: Features {
                tense: Some(Tense::Past),
                person: Some(person),
                ..Default::default()
            },
        });
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stub_returns_error() {
        let analyzer = StubAnalyzer;
        assert!(matches!(
            analyzer.analyze("नेपाल"),
            Err(VyakaranError::NotImplemented)
        ));
    }

    #[cfg(feature = "vyakaran-mvp")]
    #[test]
    fn nominal_case_and_plural_detected() {
        let analyzer = RuleBasedAnalyzer;
        let analyses = analyzer
            .analyze("केटाहरूलाई")
            .expect("analysis should succeed");
        let m = analyses
            .iter()
            .find(|a| a.features.case == Some(Case::Dative))
            .expect("expected nominal dative analysis");
        assert_eq!(m.features.number, Some(Number::Plural));
        assert_eq!(m.suffix.as_deref(), Some("हरूलाई"));
    }

    #[cfg(feature = "vyakaran-mvp")]
    #[test]
    fn dwara_marks_instrumental_with_or_without_plural() {
        for (word, lemma, suffix, number) in [
            ("परिषद्द्वारा", "परिषद्", "द्वारा", Number::Singular),
            ("शिक्षकहरूद्वारा", "शिक्षक", "हरूद्वारा", Number::Plural),
        ] {
            let analyses = RuleBasedAnalyzer.analyze(word).unwrap();
            assert!(
                analyses.iter().any(|a| a.lemma == lemma
                    && a.suffix.as_deref() == Some(suffix)
                    && a.features.number == Some(number)
                    && a.features.case == Some(Case::Instrumental)),
                "{word}: {analyses:?}"
            );
        }
    }

    #[cfg(feature = "vyakaran-mvp")]
    #[test]
    fn oblique_o_to_a_recovers_lemma() {
        let analyzer = RuleBasedAnalyzer;
        let analyses = analyzer.analyze("केटालाई").expect("analysis should succeed");
        let m = analyses
            .iter()
            .find(|a| a.features.case == Some(Case::Dative))
            .expect("expected nominal dative analysis");
        assert_eq!(m.lemma, "केटो");
    }

    #[cfg(feature = "vyakaran-mvp")]
    #[test]
    fn verbal_infinitive_detected() {
        let analyzer = RuleBasedAnalyzer;
        let analyses = analyzer.analyze("लेखनु").expect("analysis should succeed");
        assert!(
            analyses
                .iter()
                .any(|a| a.suffix.as_deref() == Some("नु")
                    && a.features.tense == Some(Tense::Unknown))
        );
    }
}
