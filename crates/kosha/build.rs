//! Build script for varnavinyas-kosha.
//!
//! Pre-builds the FST from `data/words.txt` at compile time so the WASM
//! artifact embeds compact FST bytes (~1-3 MB) rather than the raw word list
//! (~4.9 MB). The FST is reconstructed at runtime with near-zero cost.

use std::path::PathBuf;

fn main() {
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let words_path = manifest_dir.join("../../data/words.txt");
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let fst_out = out_dir.join("words.fst");
    let shaping_out = out_dir.join("shaping_words.txt");
    let headwords_path = manifest_dir.join("../../data/headwords.tsv");
    let subset_out = out_dir.join("headwords_subset.rs");

    // Trigger rebuild only when the word list or headword table changes.
    println!("cargo:rerun-if-changed={}", words_path.display());
    println!("cargo:rerun-if-changed={}", headwords_path.display());

    let words_data = std::fs::read_to_string(&words_path).expect("data/words.txt must exist");

    let words: Vec<&str> = words_data.lines().filter(|l| !l.is_empty()).collect();

    // words.txt is pre-sorted by UTF-8 bytes (LC_ALL=C sort).
    let fst_bytes = build_fst_set(&words);
    std::fs::write(&fst_out, &fst_bytes).expect("failed to write pre-built FST");

    // Emit only words containing ZWNJ/ZWJ so runtime alias setup avoids
    // streaming all ~209K FST entries on startup.
    let mut shaping_words = String::new();
    for word in &words {
        if word.contains(['\u{200c}', '\u{200d}']) {
            shaping_words.push_str(word);
            shaping_words.push('\n');
        }
    }
    std::fs::write(&shaping_out, shaping_words).expect("failed to write shaping words");

    // Prove at compile time whether every headword exists in `words.txt`, so
    // `Kosha::contains()` can safely short-circuit via the O(1) headword map.
    let headwords_data =
        std::fs::read_to_string(&headwords_path).expect("data/headwords.tsv must exist");
    let word_set: std::collections::HashSet<&str> = words.iter().copied().collect();
    let headwords_subset = headwords_data.lines().all(|line| {
        let word = line.split_once('\t').map_or(line, |(w, _)| w).trim();
        word.is_empty() || word_set.contains(word)
    });
    std::fs::write(
        &subset_out,
        format!("const PREBUILT_HEADWORDS_SUBSET_OF_FST: bool = {headwords_subset};\n"),
    )
    .expect("failed to write headwords_subset.rs");
}

fn build_fst_set(words: &[&str]) -> Vec<u8> {
    // Mirrors crates/kosha/src/builder.rs. Duplicated here because build
    // scripts can only use build-dependencies, not the crate itself.
    let mut builder = fst::SetBuilder::memory();
    for word in words {
        builder.insert(word).expect("words must be sorted");
    }
    builder.into_inner().expect("FST build should succeed")
}
