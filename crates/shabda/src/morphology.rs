use crate::origin::{Origin, classify};
use crate::tables;
use std::collections::HashSet;
use varnavinyas_kosha::{Kosha, kosha};

const MAX_PREFIX_DEPTH: usize = 2;
const MAX_SUFFIX_DEPTH: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AffixKind {
    Prefix,
    PluralMarker,
    CaseMarker,
    Particle,
    Postposition,
    ComparisonMarker,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AffixSegment {
    pub text: String,
    pub kind: AffixKind,
}

#[derive(Clone, Copy)]
struct SupportGroup {
    items: &'static [&'static str],
    kind: AffixKind,
    repeatable: bool,
}

const SUPPORT_SUFFIX_GROUPS: &[SupportGroup] = &[
    SupportGroup {
        items: tables::PARTICLES,
        kind: AffixKind::Particle,
        repeatable: false,
    },
    SupportGroup {
        items: tables::CASE_MARKERS,
        kind: AffixKind::CaseMarker,
        repeatable: true,
    },
    SupportGroup {
        items: tables::PLURAL_MARKERS,
        kind: AffixKind::PluralMarker,
        repeatable: false,
    },
];

#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct LexicalSupport {
    known_word: bool,
    known_headword: bool,
}

impl LexicalSupport {
    fn is_exact(self) -> bool {
        self.known_word || self.known_headword
    }
}

fn lexical_support(word: &str, lex: &Kosha) -> LexicalSupport {
    LexicalSupport {
        known_word: lex.contains(word),
        known_headword: lex.lookup(word).is_some(),
    }
}

/// How the stripped `stem` of an [`AffixAnalysis`] is supported by lexical evidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum StemSupport {
    /// Supported only because the surface word itself matches a suffixed form of the stem.
    SelfSibling,
    /// Supported via prefix stripping to an attested root.
    PrefixedRoot,
    /// Supported by a different attested suffixed sibling in the lexicon.
    IndependentSibling,
    /// Supported as a progressive verb stem.
    ProgressiveVerb,
    /// Supported as an attested non-headword form in `words.txt`.
    KnownWord,
    /// Supported directly as an attested headword in `headwords.tsv`.
    Headword,
}

impl StemSupport {
    /// Returns whether the stripped stem itself is directly attested in the lexicon.
    pub fn is_attested(self) -> bool {
        matches!(self, Self::KnownWord | Self::Headword)
    }
}

fn suffixed_sibling_support(
    word: &str,
    surface: &str,
    lex: &Kosha,
    buf: &mut String,
) -> (bool, bool) {
    let mut independent = false;
    let mut self_match = false;
    buf.clear();
    buf.push_str(word);
    let base_len = buf.len();
    for suffix in tables::PARTICLES
        .iter()
        .chain(tables::CASE_MARKERS.iter())
        .chain(tables::PLURAL_MARKERS.iter())
    {
        buf.truncate(base_len);
        buf.push_str(suffix);
        if lex.contains(buf.as_str()) || lex.lookup(buf.as_str()).is_some() {
            if buf.as_str() == surface {
                self_match = true;
            } else {
                independent = true;
                break;
            }
        }
    }
    (independent, self_match)
}

fn normalize_suffix_label(sfx: &str) -> String {
    match sfx {
        "ि" => "इ".to_string(),
        "ी" => "ई".to_string(),
        "ु" => "उ".to_string(),
        "ू" => "ऊ".to_string(),
        _ => sfx.to_string(),
    }
}

/// Structured result for conservative prefix/suffix analysis.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AffixAnalysis {
    /// Original surface form.
    pub surface: String,
    /// Surface stem after removing only outer suffixes/particles.
    pub stem: String,
    /// Base root after removing recognized prefixes from `stem`.
    pub root: String,
    /// Recognized prefixes in outer-to-inner order.
    pub prefixes: Vec<String>,
    /// Recognized prefix segments with explicit kind metadata.
    pub prefix_segments: Vec<AffixSegment>,
    /// Recognized suffixes/particles in inner-to-outer order.
    pub suffixes: Vec<String>,
    /// Recognized suffix segments with explicit kind metadata.
    pub suffix_segments: Vec<AffixSegment>,
    /// Provenance of lexical support for `stem`.
    pub stem_support: StemSupport,
    /// Whether `surface == stem + suffixes.concat()` without shared-onset overlap.
    pub exact_suffix_concat: bool,
    /// Stable ranking score. Higher is better.
    pub score: u16,
}

fn is_exact_suffix_concat(surface: &str, stem: &str, suffixes: &[String]) -> bool {
    let Some(mut rest) = surface.strip_prefix(stem) else {
        return false;
    };
    if suffixes.is_empty() {
        return rest.is_empty();
    }
    let expected_len: usize = suffixes.iter().map(String::len).sum();
    if rest.len() != expected_len {
        return false;
    }
    for suffix in suffixes {
        let Some(next) = rest.strip_prefix(suffix.as_str()) else {
            return false;
        };
        rest = next;
    }
    rest.is_empty()
}

#[derive(Clone, Copy)]
struct CachedSupport {
    lexical: LexicalSupport,
    progressive_verb: bool,
    sibling: Option<(bool, bool)>,
}

struct SupportCache<'a> {
    entries: Vec<(&'a str, CachedSupport)>,
}

impl<'a> SupportCache<'a> {
    fn new() -> Self {
        Self {
            entries: Vec::with_capacity(8),
        }
    }

    fn base(&mut self, word: &'a str, lex: &Kosha) -> CachedSupport {
        if let Some(&(_, cached)) = self.entries.iter().find(|&&(k, _)| k == word) {
            return cached;
        }
        let cached = CachedSupport {
            lexical: if word.is_empty() {
                LexicalSupport::default()
            } else {
                lexical_support(word, lex)
            },
            progressive_verb: !word.is_empty() && crate::has_supported_progressive_form(word),
            sibling: None,
        };
        self.entries.push((word, cached));
        cached
    }

    fn sibling(
        &mut self,
        word: &'a str,
        surface: &str,
        lex: &Kosha,
        buf: &mut String,
    ) -> (bool, bool) {
        if let Some(pos) = self.entries.iter().position(|&(k, _)| k == word) {
            if let Some(sib) = self.entries[pos].1.sibling {
                return sib;
            }
            let sib = suffixed_sibling_support(word, surface, lex, buf);
            self.entries[pos].1.sibling = Some(sib);
            return sib;
        }
        let mut cached = CachedSupport {
            lexical: if word.is_empty() {
                LexicalSupport::default()
            } else {
                lexical_support(word, lex)
            },
            progressive_verb: !word.is_empty() && crate::has_supported_progressive_form(word),
            sibling: None,
        };
        let sib = suffixed_sibling_support(word, surface, lex, buf);
        cached.sibling = Some(sib);
        self.entries.push((word, cached));
        sib
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct RawAnalysis<'a> {
    stem: &'a str,
    root: &'a str,
    prefixes: [&'static str; MAX_PREFIX_DEPTH],
    prefix_len: u8,
    suffixes: [(&'static str, AffixKind); MAX_SUFFIX_DEPTH],
    suffix_len: u8,
    lexical: LexicalSupport,
    suffixed_sibling: Option<bool>,
}

impl<'a> RawAnalysis<'a> {
    fn same_key(&self, other: &Self) -> bool {
        self.stem == other.stem
            && self.root == other.root
            && self.prefix_len == other.prefix_len
            && self.prefixes[..self.prefix_len as usize]
                == other.prefixes[..other.prefix_len as usize]
            && self.suffix_len == other.suffix_len
            && (0..self.suffix_len as usize).all(|i| self.suffixes[i].0 == other.suffixes[i].0)
    }

    fn base_score(&self, surface_chars: u16) -> u16 {
        let mut score = 0u16;
        if self.lexical.known_word {
            score += 100;
        }
        if self.lexical.known_headword {
            score += 150;
        }
        score += (self.prefix_len as u16) * 20;
        score += (self.suffix_len as u16) * 15;
        if self.prefix_len > 0 || self.suffix_len > 0 {
            score += 10;
        }
        score + surface_chars
    }

    fn min_score(&self, surface_chars: u16) -> u16 {
        self.base_score(surface_chars)
            + if self.suffixed_sibling == Some(true) {
                60
            } else {
                0
            }
    }

    fn max_score(&self, surface_chars: u16) -> u16 {
        self.base_score(surface_chars)
            + if self.suffixed_sibling == Some(false) {
                0
            } else {
                60
            }
    }

    fn cmp_exact(&self, other: &Self, score_self: u16, score_other: u16) -> std::cmp::Ordering {
        score_other
            .cmp(&score_self)
            .then_with(|| other.suffix_len.cmp(&self.suffix_len))
            .then_with(|| other.prefix_len.cmp(&self.prefix_len))
            .then_with(|| other.stem.chars().count().cmp(&self.stem.chars().count()))
            .then_with(|| self.stem.as_bytes().cmp(other.stem.as_bytes()))
            .then_with(|| self.root.as_bytes().cmp(other.root.as_bytes()))
    }

    fn materialize(
        self,
        surface: &str,
        score: u16,
        lex: &Kosha,
        cache: &mut SupportCache<'a>,
        buf: &mut String,
    ) -> AffixAnalysis {
        let prefix_count = self.prefix_len as usize;
        let suffix_count = self.suffix_len as usize;
        let prefixes: Vec<String> = self.prefixes[..prefix_count]
            .iter()
            .map(|&s| s.to_string())
            .collect();
        let prefix_segments: Vec<AffixSegment> = self.prefixes[..prefix_count]
            .iter()
            .map(|&s| AffixSegment {
                text: s.to_string(),
                kind: AffixKind::Prefix,
            })
            .collect();
        let suffixes: Vec<String> = self.suffixes[..suffix_count]
            .iter()
            .rev()
            .map(|&(s, _)| s.to_string())
            .collect();
        let suffix_segments: Vec<AffixSegment> = self.suffixes[..suffix_count]
            .iter()
            .rev()
            .map(|&(s, kind)| AffixSegment {
                text: s.to_string(),
                kind,
            })
            .collect();

        let stem_cached = cache.base(self.stem, lex);
        let stem_support = if stem_cached.lexical.known_headword {
            StemSupport::Headword
        } else if stem_cached.lexical.known_word {
            StemSupport::KnownWord
        } else if stem_cached.progressive_verb {
            StemSupport::ProgressiveVerb
        } else if cache.sibling(self.stem, surface, lex, buf).0 {
            StemSupport::IndependentSibling
        } else if prefix_count > 0 {
            StemSupport::PrefixedRoot
        } else {
            StemSupport::SelfSibling
        };

        let exact_suffix_concat = is_exact_suffix_concat(surface, self.stem, &suffixes);

        AffixAnalysis {
            surface: surface.to_string(),
            stem: self.stem.to_string(),
            root: self.root.to_string(),
            prefixes,
            prefix_segments,
            suffixes,
            suffix_segments,
            stem_support,
            exact_suffix_concat,
            score,
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn collect_prefixed_raw<'a>(
    surface: &'a str,
    stem: &'a str,
    current: &'a str,
    prefixes: &mut [&'static str; MAX_PREFIX_DEPTH],
    prefix_len: usize,
    suffixes: &[(&'static str, AffixKind); MAX_SUFFIX_DEPTH],
    suffix_len: usize,
    out: &mut Vec<RawAnalysis<'a>>,
    lex: &Kosha,
    cache: &mut SupportCache<'a>,
    buf: &mut String,
) -> bool {
    if !current.is_empty() {
        let cached = cache.base(current, lex);
        let (supported, suffixed_sibling) = if cached.lexical.is_exact() || cached.progressive_verb
        {
            (true, cached.sibling.map(|(ind, self_m)| ind || self_m))
        } else {
            let (ind, self_m) = cache.sibling(current, surface, lex, buf);
            (ind || self_m, Some(ind || self_m))
        };
        if supported {
            let candidate = RawAnalysis {
                stem,
                root: current,
                prefixes: *prefixes,
                prefix_len: prefix_len as u8,
                suffixes: *suffixes,
                suffix_len: suffix_len as u8,
                lexical: cached.lexical,
                suffixed_sibling,
            };
            if !out.iter().any(|existing| existing.same_key(&candidate)) {
                out.push(candidate);
            }
        }
        // A progressive's linking form is verbal, not a Sanskrit prefix (परि),
        // and its internal auxiliary ending must remain part of the base.
        if cached.progressive_verb {
            return true;
        }
    }

    if prefix_len >= MAX_PREFIX_DEPTH {
        return false;
    }

    for &(prefix, sandhi_form, _) in tables::PREFIX_FORMS.iter() {
        let Some(rest) = current.strip_prefix(sandhi_form) else {
            continue;
        };
        let min_root_chars = if matches!(sandhi_form, "अ" | "आ") {
            4
        } else {
            2
        };
        if rest.len() < min_root_chars || rest.chars().count() < min_root_chars {
            continue;
        }

        prefixes[prefix_len] = prefix;
        collect_prefixed_raw(
            surface,
            stem,
            rest,
            prefixes,
            prefix_len + 1,
            suffixes,
            suffix_len,
            out,
            lex,
            cache,
            buf,
        );
    }
    false
}

#[allow(clippy::too_many_arguments)]
fn collect_suffix_group_raw<'a>(
    surface: &'a str,
    current: &'a str,
    suffixes: &mut [(&'static str, AffixKind); MAX_SUFFIX_DEPTH],
    suffix_len: usize,
    group_index: usize,
    check_prefixes: bool,
    out: &mut Vec<RawAnalysis<'a>>,
    lex: &Kosha,
    cache: &mut SupportCache<'a>,
    buf: &mut String,
) -> bool {
    let is_progressive = if check_prefixes {
        let mut prefixes = [""; MAX_PREFIX_DEPTH];
        collect_prefixed_raw(
            surface,
            current,
            current,
            &mut prefixes,
            0,
            suffixes,
            suffix_len,
            out,
            lex,
            cache,
            buf,
        )
    } else {
        false
    };

    if is_progressive {
        return true;
    }
    if group_index >= SUPPORT_SUFFIX_GROUPS.len() || suffix_len >= MAX_SUFFIX_DEPTH {
        return false;
    }

    collect_suffix_group_raw(
        surface,
        current,
        suffixes,
        suffix_len,
        group_index + 1,
        false,
        out,
        lex,
        cache,
        buf,
    );

    let group = SUPPORT_SUFFIX_GROUPS[group_index];
    for &suffix in group.items {
        for rest in suffix_rest_candidates(current, suffix, lex, buf)
            .into_iter()
            .flatten()
        {
            let kind = crate::relational_suffixes::suffix_kind(suffix).unwrap_or(group.kind);
            suffixes[suffix_len] = (suffix, kind);
            let skip_next = if group.repeatable {
                collect_suffix_group_raw(
                    surface,
                    rest,
                    suffixes,
                    suffix_len + 1,
                    group_index,
                    true,
                    out,
                    lex,
                    cache,
                    buf,
                )
            } else {
                false
            };
            if !skip_next {
                collect_suffix_group_raw(
                    surface,
                    rest,
                    suffixes,
                    suffix_len + 1,
                    group_index + 1,
                    !group.repeatable,
                    out,
                    lex,
                    cache,
                    buf,
                );
            }
        }
    }
    false
}

fn suffix_rest_candidates<'a>(
    current: &'a str,
    suffix: &str,
    lex: &Kosha,
    buf: &mut String,
) -> [Option<&'a str>; 2] {
    let mut out = [None; 2];
    // A homographic noun (हाम) cannot establish a derivation for a pronoun
    // (हामी). Preserve pronouns unless their own metadata states the relation,
    // as in तिनी [तिन+ई]. This applies to both decomposition algorithms.
    if matches!(suffix, "ई" | "ी") {
        if let Some(entry) = lex.lookup(current) {
            if varnavinyas_kosha::part_of_speech::is_pronoun(entry.pos) {
                let explicit = current.strip_suffix(suffix).is_some_and(|root| {
                    buf.clear();
                    buf.push('[');
                    buf.push_str(root);
                    buf.push_str("+ई]");
                    entry.pos.contains(buf.as_str())
                });
                if !explicit {
                    return out;
                }
            }
        }
    }
    let mut len = 0usize;

    if let Some(rest) = current.strip_suffix(suffix) {
        if !rest.is_empty() {
            out[len] = Some(rest);
            len += 1;
        }
    }

    let mut suffix_chars = suffix.chars();
    let Some(onset) = suffix_chars.next() else {
        return out;
    };
    let tail = suffix_chars.as_str();
    if tail.is_empty() {
        return out;
    }

    // Shared-onset form: the suffix starts with the same consonant the stem
    // already ends with, so the surface may carry only the suffix tail.
    if let Some(rest) = current.strip_suffix(tail) {
        if !rest.is_empty()
            && rest.ends_with(onset)
            && out[0] != Some(rest)
            && current.chars().count() > suffix.chars().count()
        {
            out[len] = Some(rest);
        }
    }

    out
}

/// Collect conservative affix analyses for a surface form.
pub fn analyze_affixes(word: &str) -> Vec<AffixAnalysis> {
    if word.is_empty() {
        return Vec::new();
    }

    let lex = kosha();
    let mut raw = Vec::new();
    let mut cache = SupportCache::new();
    let mut buf = String::with_capacity(word.len() + 24);
    let mut suffixes = [("", AffixKind::Particle); MAX_SUFFIX_DEPTH];
    collect_suffix_group_raw(
        word,
        word,
        &mut suffixes,
        0,
        0,
        true,
        &mut raw,
        lex,
        &mut cache,
        &mut buf,
    );
    if raw.is_empty() {
        return Vec::new();
    }
    let surface_chars = word.chars().count() as u16;
    let mut scored: Vec<(RawAnalysis<'_>, u16)> = raw
        .into_iter()
        .map(|cand| {
            let has_sib = match cand.suffixed_sibling {
                Some(b) => b,
                None => {
                    let (ind, self_m) = cache.sibling(cand.root, word, lex, &mut buf);
                    ind || self_m
                }
            };
            let score = cand.base_score(surface_chars) + if has_sib { 60 } else { 0 };
            (cand, score)
        })
        .collect();
    scored.sort_by(|&(a, sa), &(b, sb)| a.cmp_exact(&b, sa, sb));
    scored
        .into_iter()
        .map(|(cand, score)| cand.materialize(word, score, lex, &mut cache, &mut buf))
        .collect()
}

/// Return the highest-ranked affix analysis for a surface form.
pub fn best_analysis(word: &str) -> Option<AffixAnalysis> {
    if word.is_empty() {
        return None;
    }

    let lex = kosha();
    let mut raw = Vec::new();
    let mut cache = SupportCache::new();
    let mut buf = String::with_capacity(word.len() + 24);
    let mut suffixes = [("", AffixKind::Particle); MAX_SUFFIX_DEPTH];
    collect_suffix_group_raw(
        word,
        word,
        &mut suffixes,
        0,
        0,
        true,
        &mut raw,
        lex,
        &mut cache,
        &mut buf,
    );
    if raw.is_empty() {
        return None;
    }
    let surface_chars = word.chars().count() as u16;
    if raw.len() == 1 {
        let only = raw[0];
        let has_sib = match only.suffixed_sibling {
            Some(b) => b,
            None => {
                let (ind, self_m) = cache.sibling(only.root, word, lex, &mut buf);
                ind || self_m
            }
        };
        let score = only.base_score(surface_chars) + if has_sib { 60 } else { 0 };
        return Some(only.materialize(word, score, lex, &mut cache, &mut buf));
    }

    // Only resolve `suffixed_sibling` for candidates whose score interval
    // [min_score, max_score] can possibly tie or beat the highest min_score.
    let best_min = raw
        .iter()
        .map(|c| c.min_score(surface_chars))
        .max()
        .unwrap_or(0);
    let mut best: Option<(RawAnalysis<'_>, u16)> = None;
    for cand in raw {
        if cand.max_score(surface_chars) < best_min {
            continue;
        }
        let has_sib = match cand.suffixed_sibling {
            Some(b) => b,
            None => {
                let (ind, self_m) = cache.sibling(cand.root, word, lex, &mut buf);
                ind || self_m
            }
        };
        let score = cand.base_score(surface_chars) + if has_sib { 60 } else { 0 };
        match best {
            None => best = Some((cand, score)),
            Some((cur, cur_score)) => {
                if cand.cmp_exact(&cur, score, cur_score) == std::cmp::Ordering::Less {
                    best = Some((cand, score));
                }
            }
        }
    }
    best.map(|(cand, score)| cand.materialize(word, score, lex, &mut cache, &mut buf))
}

fn has_supported_prefixed_form<'a>(
    current: &'a str,
    prefix_depth: usize,
    lex: &Kosha,
    cache: &mut SupportCache<'a>,
    buf: &mut String,
) -> bool {
    if !current.is_empty() {
        let cached = cache.base(current, lex);
        if cached.lexical.is_exact() || cached.progressive_verb {
            return true;
        }
        let (ind, self_m) = cache.sibling(current, "", lex, buf);
        if ind || self_m {
            return true;
        }
    }
    if prefix_depth >= MAX_PREFIX_DEPTH {
        return false;
    }
    for &(_prefix, sandhi_form, _) in tables::PREFIX_FORMS.iter() {
        let Some(rest) = current.strip_prefix(sandhi_form) else {
            continue;
        };
        let min_root_chars = if matches!(sandhi_form, "अ" | "आ") {
            4
        } else {
            2
        };
        if rest.len() < min_root_chars || rest.chars().count() < min_root_chars {
            continue;
        }
        if has_supported_prefixed_form(rest, prefix_depth + 1, lex, cache, buf) {
            return true;
        }
    }
    false
}

fn has_supported_suffix_group<'a>(
    current: &'a str,
    group_index: usize,
    suffix_depth: usize,
    check_prefixes: bool,
    lex: &Kosha,
    cache: &mut SupportCache<'a>,
    buf: &mut String,
) -> bool {
    if check_prefixes && has_supported_prefixed_form(current, 0, lex, cache, buf) {
        return true;
    }
    if group_index >= SUPPORT_SUFFIX_GROUPS.len() || suffix_depth >= MAX_SUFFIX_DEPTH {
        return false;
    }
    if has_supported_suffix_group(
        current,
        group_index + 1,
        suffix_depth,
        false,
        lex,
        cache,
        buf,
    ) {
        return true;
    }
    for &suffix in SUPPORT_SUFFIX_GROUPS[group_index].items {
        for rest in suffix_rest_candidates(current, suffix, lex, buf)
            .into_iter()
            .flatten()
        {
            if SUPPORT_SUFFIX_GROUPS[group_index].repeatable
                && has_supported_suffix_group(
                    rest,
                    group_index,
                    suffix_depth + 1,
                    true,
                    lex,
                    cache,
                    buf,
                )
            {
                return true;
            }
            if has_supported_suffix_group(
                rest,
                group_index + 1,
                suffix_depth + 1,
                !SUPPORT_SUFFIX_GROUPS[group_index].repeatable,
                lex,
                cache,
                buf,
            ) {
                return true;
            }
        }
    }
    false
}

/// Return whether a surface form is supported by exact lexicon evidence or by a
/// conservative prefix/suffix analysis over a supported stem.
pub fn has_supported_analysis(word: &str) -> bool {
    if word.is_empty() {
        return false;
    }
    let lex = kosha();
    if lex.contains(word)
        || lex.lookup(word).is_some()
        || crate::has_supported_progressive_form(word)
    {
        return true;
    }
    let mut cache = SupportCache::new();
    cache.entries.push((
        word,
        CachedSupport {
            lexical: LexicalSupport::default(),
            progressive_verb: false,
            sibling: None,
        },
    ));
    let mut buf = String::with_capacity(word.len() + 24);
    has_supported_suffix_group(word, 0, 0, true, lex, &mut cache, &mut buf)
}

fn candidate_score(
    original: &str,
    prefixes: &[String],
    suffixes: &[String],
    known_word: bool,
    known_headword: bool,
) -> u16 {
    let mut score = 0;
    if known_word {
        score += 100;
    }
    if known_headword {
        score += 150;
    }
    score += (prefixes.len() as u16) * 20;
    score += (suffixes.len() as u16) * 15;
    if !prefixes.is_empty() || !suffixes.is_empty() {
        score += 10;
    }
    score += original.chars().count() as u16;
    score
}

fn push_candidate(
    candidates: &mut Vec<RootCandidate>,
    seen: &mut HashSet<String>,
    original: &str,
    root: &str,
    prefixes: &[String],
    suffixes: &[String],
) {
    let lex = kosha();
    let support = lexical_support(root, lex);
    let known_word = support.known_word;
    let known_headword = support.known_headword;
    if !known_word && !known_headword {
        return;
    }

    let key = format!("{}|{}|{}", root, prefixes.join("+"), suffixes.join("+"));
    if !seen.insert(key) {
        return;
    }

    candidates.push(RootCandidate {
        root: root.to_string(),
        prefixes: prefixes.to_vec(),
        suffixes: suffixes.to_vec(),
        origin: classify(root),
        known_word,
        known_headword,
        score: candidate_score(original, prefixes, suffixes, known_word, known_headword),
    });
}

#[allow(clippy::too_many_arguments)]
fn recurse_suffix_groups(
    original: &str,
    current: &str,
    prefixes: &[String],
    suffixes: &mut Vec<String>,
    group_index: usize,
    groups: &[SuffixGroup],
    candidates: &mut Vec<RootCandidate>,
    seen: &mut HashSet<String>,
) {
    if group_index >= groups.len() {
        return;
    }

    recurse_suffix_groups(
        original,
        current,
        prefixes,
        suffixes,
        group_index + 1,
        groups,
        candidates,
        seen,
    );

    let min_root_chars = if prefixes.is_empty() { 1 } else { 4 };
    let lex = kosha();
    let mut buf = String::new();
    for &suffix in groups[group_index].items {
        for rest in suffix_rest_candidates(current, suffix, lex, &mut buf)
            .into_iter()
            .flatten()
        {
            if rest.chars().count() < min_root_chars {
                continue;
            }

            suffixes.push(normalize_suffix_label(suffix));
            push_candidate(candidates, seen, original, rest, prefixes, suffixes);

            if groups[group_index].repeatable {
                recurse_suffix_groups(
                    original,
                    rest,
                    prefixes,
                    suffixes,
                    group_index,
                    groups,
                    candidates,
                    seen,
                );
            }

            recurse_suffix_groups(
                original,
                rest,
                prefixes,
                suffixes,
                group_index + 1,
                groups,
                candidates,
                seen,
            );
            suffixes.pop();
        }
    }
}

fn sorted_candidates(mut candidates: Vec<RootCandidate>) -> Vec<RootCandidate> {
    candidates.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| b.known_headword.cmp(&a.known_headword))
            .then_with(|| b.known_word.cmp(&a.known_word))
            .then_with(|| b.root.chars().count().cmp(&a.root.chars().count()))
            .then_with(|| a.root.as_bytes().cmp(b.root.as_bytes()))
            .then_with(|| a.prefixes.cmp(&b.prefixes))
            .then_with(|| a.suffixes.cmp(&b.suffixes))
    });
    candidates
}

/// Morphological decomposition of a word.
#[derive(Debug, Clone)]
pub struct Morpheme {
    /// The root form after stripping prefixes and suffixes.
    pub root: String,
    /// उपसर्ग (prefixes) found.
    pub prefixes: Vec<String>,
    /// प्रत्यय (suffixes) found.
    pub suffixes: Vec<String>,
    /// Origin classification.
    pub origin: Origin,
}

/// A lexicon-backed root candidate for dictionary fallback and lookup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RootCandidate {
    /// The proposed root form.
    pub root: String,
    /// Prefixes stripped from the input.
    pub prefixes: Vec<String>,
    /// Suffixes stripped from the input.
    pub suffixes: Vec<String>,
    /// Origin classification for the root form.
    pub origin: Origin,
    /// Whether the root exists in the kosha word-form lexicon.
    pub known_word: bool,
    /// Whether the root exists as a headword with metadata.
    pub known_headword: bool,
    /// A stable ranking score. Higher is better.
    pub score: u16,
}

#[derive(Clone, Copy)]
struct SuffixGroup {
    items: &'static [&'static str],
    repeatable: bool,
}

/// Decompose a word into morphological components.
pub fn decompose(word: &str) -> Morpheme {
    if word.is_empty() {
        return Morpheme {
            root: String::new(),
            prefixes: Vec::new(),
            suffixes: Vec::new(),
            origin: Origin::Deshaj,
        };
    }

    let origin = classify(word);
    let mut remaining = word.to_string();
    let mut prefixes = Vec::new();
    let mut suffixes = Vec::new();
    let lex = kosha();

    // Strip known prefixes (including sandhi-ed forms)
    // For consonant assimilation like उत् + ल → उल्ल:
    // We strip "उल्" and the remaining starts with "ल" (the doubled consonant)
    for &(prefix, sandhi_form, _root_prefix) in tables::PREFIX_FORMS.iter() {
        if let Some(rest) = remaining.strip_prefix(sandhi_form) {
            // Short prefixes (≤1 Devanagari char, e.g., अ, आ) require longer roots
            // to prevent over-decomposition (e.g., आगो → prefix अ + root गो).
            let min_root = if sandhi_form.chars().count() <= 1 {
                4
            } else {
                2
            };
            if rest.chars().count() >= min_root && lex.contains(rest) {
                prefixes.push(prefix.to_string());
                remaining = rest.to_string();
                break; // Only strip one prefix for now
            }
        }
    }

    // Strip known suffixes.
    // When a prefix was already found, require the remaining root after suffix
    // stripping to have at least 4 chars (roughly 2 Devanagari syllables) to
    // prevent over-decomposition (e.g., उल्लिखित → root stays "लिखित", not "लिख").
    #[cfg(feature = "iterative-decompose")]
    {
        // 3-phase iterative: Case marker → Plural → Derivational
        let min_root_chars = if prefixes.is_empty() { 1 } else { 4 };
        // Phase 1: Case markers (postpositions) — loop to strip stacked markers
        // e.g., गाईप्रतिको → strip को → गाईप्रति → strip प्रति → गाई
        let mut buf = String::new();
        loop {
            let mut found = false;
            for &sfx in tables::CASE_MARKERS.iter() {
                let mut matched = None;
                for rest in suffix_rest_candidates(&remaining, sfx, lex, &mut buf)
                    .into_iter()
                    .flatten()
                {
                    if rest.chars().count() >= min_root_chars {
                        matched = Some(rest.to_string());
                        break;
                    }
                }
                if let Some(next_remaining) = matched {
                    suffixes.push(normalize_suffix_label(sfx));
                    remaining = next_remaining;
                    found = true;
                }
            }
            if !found {
                break;
            }
        }
        // Phase 2: Plural markers
        for &sfx in tables::PLURAL_MARKERS.iter() {
            let mut matched = None;
            for rest in suffix_rest_candidates(&remaining, sfx, lex, &mut buf)
                .into_iter()
                .flatten()
            {
                if rest.chars().count() >= min_root_chars {
                    matched = Some(rest.to_string());
                    break;
                }
            }
            if let Some(next_remaining) = matched {
                suffixes.push(normalize_suffix_label(sfx));
                remaining = next_remaining;
            }
        }
        // Phase 3: Derivational suffixes
        // If case/plural markers were already stripped and the remaining root is a
        // valid dictionary word, skip derivational stripping to avoid over-decomposition
        // (e.g., गाईप्रतिको → गाई is the root, not गा + ई)
        let skip_derivational = !suffixes.is_empty() && lex.contains(&remaining);
        if !skip_derivational {
            for &sfx in tables::SUFFIXES.iter() {
                let mut matched = None;
                for rest in suffix_rest_candidates(&remaining, sfx, lex, &mut buf)
                    .into_iter()
                    .flatten()
                {
                    if rest.chars().count() >= min_root_chars && lex.contains(rest) {
                        matched = Some(rest.to_string());
                        break;
                    }
                }
                if let Some(next_remaining) = matched {
                    suffixes.push(normalize_suffix_label(sfx));
                    remaining = next_remaining;
                }
            }
        }
        // Reverse so derivational is first, then plural, then case (inner → outer)
        suffixes.reverse();
    }
    #[cfg(not(feature = "iterative-decompose"))]
    {
        let min_root_chars = if prefixes.is_empty() { 1 } else { 4 };
        let mut buf = String::new();
        for &suffix in tables::SUFFIXES.iter() {
            let mut matched = None;
            for rest in suffix_rest_candidates(&remaining, suffix, lex, &mut buf)
                .into_iter()
                .flatten()
            {
                if rest.chars().count() >= min_root_chars && lex.contains(rest) {
                    suffixes.push(normalize_suffix_label(suffix));
                    matched = Some(rest.to_string());
                    break; // Only strip one suffix for now
                }
            }
            if let Some(m) = matched {
                remaining = m;
            }
        }
    }

    Morpheme {
        root: remaining,
        prefixes,
        suffixes,
        origin,
    }
}

/// Generate lexicon-backed root candidates by conservatively stripping known
/// prefixes and suffixes. Intended for dictionary lookup fallback paths.
pub fn lookup_root_candidates(word: &str) -> Vec<RootCandidate> {
    if word.is_empty() {
        return Vec::new();
    }

    let mut candidates = Vec::new();
    let mut seen = HashSet::new();

    push_candidate(&mut candidates, &mut seen, word, word, &[], &[]);

    let decomposed = decompose(word);
    push_candidate(
        &mut candidates,
        &mut seen,
        word,
        &decomposed.root,
        &decomposed.prefixes,
        &decomposed.suffixes,
    );

    #[cfg(feature = "iterative-decompose")]
    let groups = [
        SuffixGroup {
            items: tables::CASE_MARKERS,
            repeatable: true,
        },
        SuffixGroup {
            items: tables::PLURAL_MARKERS,
            repeatable: false,
        },
        SuffixGroup {
            items: tables::SUFFIXES,
            repeatable: false,
        },
    ];

    #[cfg(not(feature = "iterative-decompose"))]
    let groups = [SuffixGroup {
        items: tables::SUFFIXES,
        repeatable: false,
    }];

    let empty_prefixes: Vec<String> = Vec::new();
    recurse_suffix_groups(
        word,
        word,
        &empty_prefixes,
        &mut Vec::new(),
        0,
        &groups,
        &mut candidates,
        &mut seen,
    );

    for &(prefix, sandhi_form, _) in tables::PREFIX_FORMS.iter() {
        let Some(rest) = word.strip_prefix(sandhi_form) else {
            continue;
        };
        let min_root = if sandhi_form.chars().count() <= 1 {
            4
        } else {
            2
        };
        if rest.chars().count() < min_root {
            continue;
        }

        let prefixes = vec![prefix.to_string()];
        push_candidate(&mut candidates, &mut seen, word, rest, &prefixes, &[]);
        recurse_suffix_groups(
            word,
            rest,
            &prefixes,
            &mut Vec::new(),
            0,
            &groups,
            &mut candidates,
            &mut seen,
        );
    }

    sorted_candidates(candidates)
}

/// Return whether the word has at least one known root candidate.
pub fn has_known_root(word: &str) -> bool {
    !lookup_root_candidates(word).is_empty()
}

/// Return the highest-ranked known root candidate for the word.
pub fn best_root(word: &str) -> Option<RootCandidate> {
    lookup_root_candidates(word).into_iter().next()
}

#[cfg(test)]
mod tests {
    use super::{analyze_affixes, best_analysis};

    #[test]
    fn best_analysis_matches_analyze_affixes_score_including_sibling_bonus() {
        for word in ["नेपाल", "सरकार", "कार्यालय", "नेपालमा", "अधिकारहरू"]
        {
            let best = best_analysis(word);
            let first = analyze_affixes(word).into_iter().next();
            assert_eq!(
                best, first,
                "best_analysis diverged from analyze_affixes for {word}"
            );
        }
        assert_eq!(best_analysis("नेपाल").expect("नेपाल analysis").score, 315);
    }
}
