//! Reviewed personal middle-name and surname inventory for PS-Saisanik 5(अ)(ञ).
use std::sync::LazyLock;

use rustc_hash::FxHashSet;

use super::helpers::VIBHAKTI_TOKENS;

const DATA: &str =
    include_str!("../../../../../data/rule_inventories/personal_name_components.tsv");
const ALLOWED_SOURCES: &[&str] = &["PS-Saisanik:5(अ)(ञ)", "Editorial:personal-name-components"];

struct NameComponents {
    middle_names: FxHashSet<&'static str>,
    surnames: FxHashSet<&'static str>,
}

static COMPONENTS: LazyLock<NameComponents> = LazyLock::new(|| parse(DATA));

fn parse(data: &'static str) -> NameComponents {
    let mut middle_names = FxHashSet::default();
    let mut surnames = FxHashSet::default();
    for (line_number, [role, token, source, _status]) in
        varnavinyas_types::parse_reviewed_tsv_rows::<4>(data, "role\ttoken\tsource\treview_status")
    {
        assert!(
            !role.is_empty() && !token.is_empty(),
            "missing field on line {line_number}"
        );
        assert!(
            !token.chars().any(char::is_whitespace),
            "personal name component must be a single word on line {line_number}: {token}"
        );
        assert!(
            !source.is_empty() && source.split(';').all(|s| ALLOWED_SOURCES.contains(&s)),
            "unexpected rule source on line {line_number}: {source}"
        );
        let inserted = match role {
            "middle_name" => middle_names.insert(token),
            "surname" => surnames.insert(token),
            _ => panic!("unexpected personal name component role on line {line_number}: {role}"),
        };
        assert!(
            inserted,
            "duplicate personal name component on line {line_number}: {role} {token}"
        );
    }
    NameComponents {
        middle_names,
        surnames,
    }
}

pub(super) fn is_personal_middle_name(token: &str) -> bool {
    COMPONENTS.middle_names.contains(token)
}

pub(super) fn is_personal_surname(token: &str) -> bool {
    if COMPONENTS.surnames.contains(token) {
        return true;
    }
    VIBHAKTI_TOKENS.iter().any(|&sfx| {
        token
            .strip_suffix(sfx)
            .is_some_and(|stem| COMPONENTS.surnames.contains(stem))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inventory_contains_reviewed_personal_name_components() {
        for middle in ["बहादुर", "प्रसाद", "नारायण", "राज", "कुमारी", "नाथ"]
        {
            assert!(
                is_personal_middle_name(middle),
                "missing middle name {middle}"
            );
        }
        for surname in [
            "बुढाथोकी",
            "भट्टराई",
            "चौधरी",
            "पाण्डे",
            "महतो",
            "देवकोटा",
            "पौड्याल",
        ] {
            assert!(is_personal_surname(surname), "missing surname {surname}");
            assert!(
                is_personal_surname(&format!("{surname}को")),
                "missing case-inflected surname {surname}को"
            );
        }
        assert!(!is_personal_middle_name("दिन"));
        assert!(!is_personal_surname("दुई"));
        assert!(!is_personal_surname("दुध"));
    }
}
