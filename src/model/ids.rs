//! Identifier rules: kebab-case, starting with a lowercase letter.

/// Maximum identifier length in bytes (identifiers are ASCII).
pub const MAX_ID_LEN: usize = 32;

/// Whether `value` matches `^[a-z][a-z0-9]*(-[a-z0-9]+)*$` and fits in
/// [`MAX_ID_LEN`] bytes.
#[must_use]
pub fn is_valid_id(value: &str) -> bool {
    if value.is_empty() || value.len() > MAX_ID_LEN {
        return false;
    }
    let bytes = value.as_bytes();
    if !bytes[0].is_ascii_lowercase() {
        return false;
    }
    let mut previous_hyphen = false;
    for &byte in &bytes[1..] {
        if byte == b'-' {
            if previous_hyphen {
                return false;
            }
            previous_hyphen = true;
        } else if byte.is_ascii_lowercase() || byte.is_ascii_digit() {
            previous_hyphen = false;
        } else {
            return false;
        }
    }
    !previous_hyphen
}

/// Whether `value` is a valid project variable name: like [`is_valid_id`] but
/// underscores are also accepted as word separators (`api_crate`, `db-url`).
#[must_use]
pub fn is_valid_var_name(value: &str) -> bool {
    if value.is_empty() || value.len() > MAX_ID_LEN {
        return false;
    }
    let bytes = value.as_bytes();
    if !bytes[0].is_ascii_lowercase() {
        return false;
    }
    let mut previous_separator = false;
    for &byte in &bytes[1..] {
        if byte == b'-' || byte == b'_' {
            if previous_separator {
                return false;
            }
            previous_separator = true;
        } else if byte.is_ascii_lowercase() || byte.is_ascii_digit() {
            previous_separator = false;
        } else {
            return false;
        }
    }
    !previous_separator
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_kebab_case_ids() {
        for id in ["rust", "postgres", "cargo-clippy", "a", "a-1", "x9-y0"] {
            assert!(is_valid_id(id), "{id} should be valid");
        }
    }

    #[test]
    fn var_names_accept_snake_case_and_kebab_case() {
        for name in ["api_crate", "db-url", "x", "a_1", "a_b-c"] {
            assert!(is_valid_var_name(name), "{name} should be valid");
        }
        for name in ["", "_x", "x_", "x__y", "x-_y", "X", "a b", "1a", "a.b"] {
            assert!(!is_valid_var_name(name), "{name:?} should be invalid");
        }
        assert!(!is_valid_var_name(&"a".repeat(MAX_ID_LEN + 1)));
    }

    #[test]
    fn rejects_invalid_ids() {
        let too_long = "a".repeat(MAX_ID_LEN + 1);
        for id in [
            "",
            "Rust",
            "1rust",
            "-rust",
            "rust-",
            "a--b",
            "a_b",
            "a.b",
            "a b",
            "ru\u{00e9}st",
            too_long.as_str(),
        ] {
            assert!(!is_valid_id(id), "{id:?} should be invalid");
        }
        assert!(is_valid_id(&"a".repeat(MAX_ID_LEN)));
    }
}
