use std::ffi::{CStr, CString, c_char};
use std::os::raw::c_int;

/// Word origin classification.
///
/// Returned by `varnavinyas_classify`. Integer-backed for C ABI safety.
#[repr(C)]
pub enum Origin {
    Tatsam = 0,
    Tadbhav = 1,
    Deshaj = 2,
    Aagantuk = 3,
}

/// Transliteration scheme constants for use with `varnavinyas_transliterate`.
///
/// Pass these as `c_int` values; the function validates the discriminant.
pub const SCHEME_DEVANAGARI: c_int = 0;
pub const SCHEME_IAST: c_int = 1;

/// Punctuation mode constants for use with `varnavinyas_check_text_with_options`.
pub const PUNCTUATION_STRICT: c_int = 0;
pub const PUNCTUATION_NORMALIZED_EDITORIAL: c_int = 1;

/// Orthography mode constants for use with `varnavinyas_check_text_with_all_options`.
pub const ORTHOGRAPHY_ACADEMY_STRICT: c_int = 0;
pub const ORTHOGRAPHY_COMMON_EDITORIAL: c_int = 1;

/// Helper: convert a C string pointer to a Rust &str.
/// Returns None on null pointer or invalid UTF-8.
unsafe fn cstr_to_str<'a>(ptr: *const c_char) -> Option<&'a str> {
    if ptr.is_null() {
        return None;
    }
    unsafe { CStr::from_ptr(ptr) }.to_str().ok()
}

/// Helper: convert a Rust String to an owned C string pointer.
/// The caller must free the returned pointer with `varnavinyas_free_string`.
fn string_to_c(s: String) -> *mut c_char {
    CString::new(s)
        .map(|c| c.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

/// Convert a `c_int` scheme value to the internal `Scheme` type.
/// Returns `None` for out-of-range values.
fn parse_scheme(value: c_int) -> Option<varnavinyas_lipi::Scheme> {
    match value {
        SCHEME_DEVANAGARI => Some(varnavinyas_lipi::Scheme::Devanagari),
        SCHEME_IAST => Some(varnavinyas_lipi::Scheme::Iast),
        _ => None,
    }
}

/// Convert a `c_int` punctuation mode to internal `PunctuationMode`.
fn parse_punctuation_mode(value: c_int) -> Option<varnavinyas_parikshak::PunctuationMode> {
    match value {
        PUNCTUATION_STRICT => Some(varnavinyas_parikshak::PunctuationMode::Strict),
        PUNCTUATION_NORMALIZED_EDITORIAL => {
            Some(varnavinyas_parikshak::PunctuationMode::NormalizedEditorial)
        }
        _ => None,
    }
}

/// Convert a `c_int` orthography mode to internal `OrthographyMode`.
fn parse_orthography_mode(value: c_int) -> Option<varnavinyas_parikshak::OrthographyMode> {
    match value {
        ORTHOGRAPHY_ACADEMY_STRICT => Some(varnavinyas_parikshak::OrthographyMode::AcademyStrict),
        ORTHOGRAPHY_COMMON_EDITORIAL => {
            Some(varnavinyas_parikshak::OrthographyMode::CommonEditorial)
        }
        _ => None,
    }
}

/// Return a progressive verb reading as JSON, or the JSON string `null`.
/// The caller must free the returned pointer with `varnavinyas_free_string`.
/// Returns NULL for null or invalid UTF-8 input.
///
/// # Safety
/// `word` must be a valid null-terminated C string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn varnavinyas_analyze_progressive(word: *const c_char) -> *mut c_char {
    let Some(word) = (unsafe { cstr_to_str(word) }) else {
        return std::ptr::null_mut();
    };
    string_to_c(
        serde_json::to_string(&varnavinyas_shabda::analyze_progressive(word))
            .unwrap_or_else(|_| "null".to_string()),
    )
}

/// Check text for spelling and punctuation issues.
///
/// Returns a JSON array of diagnostics as a C string.
/// The caller must free the returned pointer with `varnavinyas_free_string`.
/// Returns NULL if `text` is null or not valid UTF-8.
///
/// # Safety
///
/// `text` must be a valid null-terminated C string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn varnavinyas_check_text(text: *const c_char) -> *mut c_char {
    let Some(text) = (unsafe { cstr_to_str(text) }) else {
        return std::ptr::null_mut();
    };
    let diags = varnavinyas_parikshak::check_text(text);
    let api_diags: Vec<varnavinyas_parikshak::ApiDiagnostic> =
        diags.into_iter().map(Into::into).collect();
    let json = serde_json::to_string(&api_diags).unwrap_or_else(|_| "[]".to_string());
    string_to_c(json)
}

/// Check text with runtime options.
///
/// `punctuation_mode` must be one of `PUNCTUATION_STRICT` or
/// `PUNCTUATION_NORMALIZED_EDITORIAL`.
///
/// Returns a JSON array of diagnostics as a C string.
/// The caller must free the returned pointer with `varnavinyas_free_string`.
/// Returns NULL on null/invalid UTF-8 text or invalid punctuation mode.
///
/// # Safety
///
/// `text` must be a valid null-terminated C string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn varnavinyas_check_text_with_options(
    text: *const c_char,
    grammar: bool,
    punctuation_mode: c_int,
    include_noop_heuristics: bool,
) -> *mut c_char {
    unsafe {
        varnavinyas_check_text_with_all_options(
            text,
            grammar,
            punctuation_mode,
            ORTHOGRAPHY_ACADEMY_STRICT,
            include_noop_heuristics,
        )
    }
}

/// Check text with all runtime options.
///
/// `punctuation_mode` must be one of `PUNCTUATION_STRICT` or
/// `PUNCTUATION_NORMALIZED_EDITORIAL`.
/// `orthography_mode` must be one of `ORTHOGRAPHY_ACADEMY_STRICT` or
/// `ORTHOGRAPHY_COMMON_EDITORIAL`.
///
/// Returns a JSON array of diagnostics as a C string.
/// The caller must free the returned pointer with `varnavinyas_free_string`.
/// Returns NULL on null/invalid UTF-8 text or invalid mode.
///
/// # Safety
///
/// `text` must be a valid null-terminated C string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn varnavinyas_check_text_with_all_options(
    text: *const c_char,
    grammar: bool,
    punctuation_mode: c_int,
    orthography_mode: c_int,
    include_noop_heuristics: bool,
) -> *mut c_char {
    let Some(text) = (unsafe { cstr_to_str(text) }) else {
        return std::ptr::null_mut();
    };
    let Some(punctuation_mode) = parse_punctuation_mode(punctuation_mode) else {
        return std::ptr::null_mut();
    };
    let Some(orthography_mode) = parse_orthography_mode(orthography_mode) else {
        return std::ptr::null_mut();
    };
    let diags = varnavinyas_parikshak::check_text_with_options(
        text,
        varnavinyas_parikshak::CheckOptions {
            grammar,
            orthography_mode,
            punctuation_mode,
            include_noop_heuristics,
        },
    );
    let api_diags: Vec<varnavinyas_parikshak::ApiDiagnostic> =
        diags.into_iter().map(Into::into).collect();
    let json = serde_json::to_string(&api_diags).unwrap_or_else(|_| "[]".to_string());
    string_to_c(json)
}

/// Check a single word.
///
/// Returns a JSON diagnostic object or `null` as a C string.
/// The caller must free the returned pointer with `varnavinyas_free_string`.
/// Returns NULL on null input or invalid UTF-8.
///
/// # Safety
///
/// `word` must be a valid null-terminated C string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn varnavinyas_check_word(word: *const c_char) -> *mut c_char {
    let Some(word) = (unsafe { cstr_to_str(word) }) else {
        return std::ptr::null_mut();
    };
    let json = match varnavinyas_parikshak::check_word(word) {
        Some(d) => serde_json::to_string(&varnavinyas_parikshak::ApiDiagnostic::from(d))
            .unwrap_or_else(|_| "null".to_string()),
        None => "null".to_string(),
    };
    string_to_c(json)
}

/// Transliterate text between Devanagari and IAST.
///
/// `from` and `to` are scheme constants: `SCHEME_DEVANAGARI` (0) or `SCHEME_IAST` (1).
/// Returns the transliterated text as a C string.
/// The caller must free the returned pointer with `varnavinyas_free_string`.
/// Returns NULL on null input, invalid UTF-8, invalid scheme value, or transliteration error.
///
/// # Safety
///
/// `input` must be a valid null-terminated C string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn varnavinyas_transliterate(
    input: *const c_char,
    from: c_int,
    to: c_int,
) -> *mut c_char {
    let Some(input) = (unsafe { cstr_to_str(input) }) else {
        return std::ptr::null_mut();
    };
    let (Some(from_scheme), Some(to_scheme)) = (parse_scheme(from), parse_scheme(to)) else {
        return std::ptr::null_mut();
    };
    match varnavinyas_lipi::transliterate(input, from_scheme, to_scheme) {
        Ok(result) => string_to_c(result),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Classify a word by its origin.
///
/// Returns `Origin::Deshaj` on null input or invalid UTF-8.
///
/// # Safety
///
/// `word` must be a valid null-terminated C string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn varnavinyas_classify(word: *const c_char) -> Origin {
    let Some(word) = (unsafe { cstr_to_str(word) }) else {
        return Origin::Deshaj;
    };
    match varnavinyas_shabda::classify(word) {
        varnavinyas_shabda::Origin::Tatsam => Origin::Tatsam,
        varnavinyas_shabda::Origin::Tadbhav => Origin::Tadbhav,
        varnavinyas_shabda::Origin::Deshaj => Origin::Deshaj,
        varnavinyas_shabda::Origin::Aagantuk => Origin::Aagantuk,
    }
}

#[derive(serde::Serialize)]
struct OriginDecisionJson {
    origin: Option<&'static str>,
    source: &'static str,
    confidence: f32,
}

/// Classify a word by its origin with evidence provenance.
///
/// Returns a JSON object with `origin` (nullable string), `source`
/// (`"override"`, `"kosha"`, `"heuristic"`, or `"unknown"`), and `confidence`.
/// The caller must free the returned pointer with `varnavinyas_free_string`.
/// Returns NULL on null input or invalid UTF-8.
///
/// # Safety
///
/// `word` must be a valid null-terminated C string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn varnavinyas_classify_with_provenance(word: *const c_char) -> *mut c_char {
    let Some(word) = (unsafe { cstr_to_str(word) }) else {
        return std::ptr::null_mut();
    };
    let decision = varnavinyas_shabda::classify_with_provenance(word);
    let payload = OriginDecisionJson {
        origin: decision
            .supported_origin()
            .map(|origin| origin.transliterated_label()),
        source: decision.source.as_str(),
        confidence: decision.confidence,
    };
    string_to_c(serde_json::to_string(&payload).unwrap_or_else(|_| "null".to_string()))
}

/// Free a string previously returned by a varnavinyas function.
///
/// Must be called on every non-NULL string returned by this library.
/// Passing NULL is a no-op.
///
/// # Safety
///
/// `ptr` must be a pointer previously returned by a varnavinyas function, or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn varnavinyas_free_string(ptr: *mut c_char) {
    if !ptr.is_null() {
        drop(unsafe { CString::from_raw(ptr) });
    }
}

/// Get the library version string.
///
/// The caller must free the returned pointer with `varnavinyas_free_string`.
#[unsafe(no_mangle)]
pub extern "C" fn varnavinyas_version() -> *mut c_char {
    string_to_c(env!("CARGO_PKG_VERSION").to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    #[test]
    fn progressive_analysis_handles_supported_unknown_and_invalid_input() {
        for (word, supported) in [("खोजिरहेको", true), ("झझझिरहेकी", false)]
        {
            let input = CString::new(word).unwrap();
            unsafe {
                let result = varnavinyas_analyze_progressive(input.as_ptr());
                assert!(!result.is_null());
                let parsed: serde_json::Value =
                    serde_json::from_str(CStr::from_ptr(result).to_str().unwrap()).unwrap();
                if supported {
                    assert_eq!(parsed["main_form"], "खोजि");
                    assert_eq!(parsed["main_lemma"], "खोज्नु");
                    assert_eq!(parsed["auxiliary_form"], "रहेको");
                    assert_eq!(parsed["auxiliary_lemma"], "रहनु");
                } else {
                    assert!(parsed.is_null());
                }
                varnavinyas_free_string(result);
            }
        }
        unsafe {
            assert!(varnavinyas_analyze_progressive(std::ptr::null()).is_null());
            let invalid = [0xffu8, 0];
            assert!(varnavinyas_analyze_progressive(invalid.as_ptr().cast()).is_null());
        }
    }

    #[test]
    fn check_text_returns_valid_json() {
        let input = CString::new("नेपाल").unwrap();
        unsafe {
            let result = varnavinyas_check_text(input.as_ptr());
            assert!(!result.is_null());
            let s = CStr::from_ptr(result).to_str().unwrap();
            let parsed: serde_json::Value = serde_json::from_str(s).unwrap();
            assert!(parsed.is_array());
            varnavinyas_free_string(result);
        }
    }

    #[test]
    fn check_text_null_returns_null() {
        unsafe {
            let result = varnavinyas_check_text(std::ptr::null());
            assert!(result.is_null());
        }
    }

    #[test]
    fn check_word_returns_json_or_null() {
        let input = CString::new("अध्यन").unwrap();
        unsafe {
            let result = varnavinyas_check_word(input.as_ptr());
            assert!(!result.is_null());
            let s = CStr::from_ptr(result).to_str().unwrap();
            let parsed: serde_json::Value = serde_json::from_str(s).unwrap();
            assert!(parsed.is_object() || parsed.is_null());
            varnavinyas_free_string(result);
        }
    }

    #[test]
    fn check_text_with_options_invalid_mode_returns_null() {
        let input = CString::new("नेपाल").unwrap();
        unsafe {
            let result = varnavinyas_check_text_with_options(input.as_ptr(), false, 99, false);
            assert!(result.is_null());
        }
    }

    #[test]
    fn check_text_with_options_grammar_emits_grammar_pass_diagnostic() {
        let input = CString::new("सूर्योदय भयो।").unwrap();
        unsafe {
            let result = varnavinyas_check_text_with_options(
                input.as_ptr(),
                true,
                PUNCTUATION_STRICT,
                false,
            );
            assert!(!result.is_null());
            let s = CStr::from_ptr(result).to_str().unwrap();
            let parsed: Vec<serde_json::Value> = serde_json::from_str(s).unwrap();
            assert!(
                parsed.iter().any(|diag| {
                    diag.get("rule_code").and_then(serde_json::Value::as_str)
                        == Some("samasa-heuristic")
                }),
                "expected grammar-pass diagnostic, got: {parsed:?}"
            );
            varnavinyas_free_string(result);
        }
    }

    #[test]
    fn transliterate_works() {
        let input = CString::new("नमस्ते").unwrap();
        unsafe {
            let result = varnavinyas_transliterate(input.as_ptr(), SCHEME_DEVANAGARI, SCHEME_IAST);
            assert!(!result.is_null());
            let s = CStr::from_ptr(result).to_str().unwrap();
            assert!(!s.is_empty());
            varnavinyas_free_string(result);
        }
    }

    #[test]
    fn transliterate_null_returns_null() {
        unsafe {
            let result =
                varnavinyas_transliterate(std::ptr::null(), SCHEME_DEVANAGARI, SCHEME_IAST);
            assert!(result.is_null());
        }
    }

    #[test]
    fn transliterate_invalid_scheme_returns_null() {
        let input = CString::new("नमस्ते").unwrap();
        unsafe {
            // Invalid from scheme
            let result = varnavinyas_transliterate(input.as_ptr(), 99, SCHEME_IAST);
            assert!(result.is_null());
            // Invalid to scheme
            let result = varnavinyas_transliterate(input.as_ptr(), SCHEME_DEVANAGARI, -1);
            assert!(result.is_null());
        }
    }

    #[test]
    fn classify_returns_valid_origin() {
        let input = CString::new("नेपाल").unwrap();
        unsafe {
            let origin = varnavinyas_classify(input.as_ptr());
            let val = origin as i32;
            assert!((0..=3).contains(&val));
        }
    }

    #[test]
    fn classify_null_returns_deshaj() {
        unsafe {
            let origin = varnavinyas_classify(std::ptr::null());
            assert_eq!(origin as i32, Origin::Deshaj as i32);
        }
    }

    #[test]
    fn classify_with_provenance_matches_shared_origin_fixtures() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../../docs/tests/origin_classification.json"
        ))
        .expect("origin_classification.json must parse");
        for case in fixture["cases"].as_array().expect("cases array") {
            let id = case["id"].as_str().expect("case id");
            let word = case["word"].as_str().expect("case word");
            let input = CString::new(word).expect("valid C string");
            unsafe {
                let ptr = varnavinyas_classify_with_provenance(input.as_ptr());
                assert!(!ptr.is_null(), "{id}: expected non-null JSON");
                let parsed: serde_json::Value =
                    serde_json::from_str(CStr::from_ptr(ptr).to_str().unwrap()).unwrap();
                varnavinyas_free_string(ptr);

                let expected = &case["expected"];
                assert_eq!(parsed["origin"], expected["origin"], "{id}: origin");
                assert_eq!(parsed["source"], expected["source"], "{id}: source");
                let actual_conf = parsed["confidence"].as_f64().expect("confidence float");
                let expected_conf = expected["confidence"].as_f64().expect("expected float");
                assert!(
                    (actual_conf - expected_conf).abs() < 1e-6,
                    "{id}: confidence {actual_conf} != {expected_conf}"
                );
            }
        }
        unsafe {
            assert!(varnavinyas_classify_with_provenance(std::ptr::null()).is_null());
            let invalid = [0xffu8, 0];
            assert!(varnavinyas_classify_with_provenance(invalid.as_ptr().cast()).is_null());
        }
    }

    #[test]
    fn free_string_null_is_noop() {
        unsafe {
            varnavinyas_free_string(std::ptr::null_mut());
        }
    }

    #[test]
    fn version_returns_valid_string() {
        let result = varnavinyas_version();
        assert!(!result.is_null());
        unsafe {
            let s = CStr::from_ptr(result).to_str().unwrap();
            assert!(s.contains("0.1.0"));
            varnavinyas_free_string(result);
        }
    }
}
