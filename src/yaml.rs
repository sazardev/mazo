//! Single coupling point with the YAML parser (`serde-saphyr`).
//!
//! Everything else in the crate goes through [`parse`], so swapping the parser
//! only touches this file. Parser-level failures become `yaml-syntax`; failures
//! that come from the Rust schema (unknown fields, wrong shapes, missing
//! fields) become `schema`.

use crate::issue::{Issue, codes};
use serde::de::DeserializeOwned;
use serde_saphyr::Error;

/// Parse YAML text into `T`, normalizing failures into a single [`Issue`].
pub fn parse<T: DeserializeOwned>(input: &str, file: &str) -> Result<T, Issue> {
    let input = input.strip_prefix('\u{feff}').unwrap_or(input);
    serde_saphyr::from_str::<T>(input).map_err(|error| convert_error(&error, file))
}

fn convert_error(error: &Error, file: &str) -> Issue {
    let inner = error.without_snippet();
    let location = error.location().map(|loc| (loc.line(), loc.column()));
    let mut detail = inner.to_string();
    if let Some((line, column)) = location {
        let suffix = format!(" at line {line}, column {column}");
        if let Some(stripped) = detail.strip_suffix(&suffix) {
            detail = stripped.to_string();
        }
        detail = format!("{file}:{line}:{column}: {detail}");
    }
    let code = if is_schema_error(inner) {
        codes::SCHEMA
    } else {
        codes::YAML_SYNTAX
    };
    Issue::error(code, detail).with_file(file)
}

/// Decide whether a deserialization error is a schema problem (shape, unknown
/// or missing fields, wrong scalar type) instead of a YAML syntax problem.
fn is_schema_error(error: &Error) -> bool {
    let is_data_error = matches!(
        error,
        Error::SerdeUnknownField { .. }
            | Error::SerdeInvalidType { .. }
            | Error::SerdeMissingField { .. }
            | Error::SerdeInvalidValue { .. }
            | Error::SerdeInvalidLength { .. }
            | Error::SerdeVariantId { .. }
            | Error::SerdeUnknownVariant { .. }
            | Error::NullIntoString { .. }
            | Error::DuplicateMappingKey { .. }
            | Error::QuotingRequired { .. }
            | Error::InvalidBooleanStrict { .. }
            | Error::UnexpectedValueForUnit { .. }
            | Error::UnexpectedValueForUnitEnumVariant { .. }
            | Error::ExpectedEmptyMappingForUnitStruct { .. }
            | Error::ExpectedStringKeyForExternallyTaggedEnum { .. }
            | Error::ExternallyTaggedEnumExpectedScalarOrMapping { .. }
            | Error::TaggedEnumMismatch { .. }
            | Error::TaggedScalarCannotDeserializeIntoString { .. }
            | Error::TaggedStructFieldName { .. }
            | Error::InvalidScalar { .. }
    );
    if is_data_error {
        return true;
    }
    if let Error::Unexpected { expected, .. } = error {
        return *expected == "sequence start" || *expected == "mapping start";
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Debug, Deserialize, PartialEq)]
    #[serde(deny_unknown_fields)]
    struct Sample {
        version: u32,
        stacks: Vec<String>,
    }

    #[test]
    fn parses_valid_yaml() {
        let sample: Sample = parse("version: 1\nstacks: [rust, postgres]\n", "mazo.yaml").unwrap();
        assert_eq!(
            sample,
            Sample {
                version: 1,
                stacks: vec!["rust".into(), "postgres".into()],
            }
        );
    }

    #[test]
    fn accepts_bom_and_crlf() {
        let sample: Sample =
            parse("\u{feff}version: 1\r\nstacks:\r\n  - rust\r\n", "mazo.yaml").unwrap();
        assert_eq!(sample.stacks, vec!["rust".to_string()]);
    }

    #[test]
    fn unknown_field_is_schema_with_location() {
        let err =
            parse::<Sample>("version: 1\nstacks: [rust]\nextra: true\n", "mazo.yaml").unwrap_err();
        assert_eq!(err.code, codes::SCHEMA);
        assert_eq!(err.file.as_deref(), Some("mazo.yaml"));
        assert!(
            err.message
                .starts_with("mazo.yaml:3:1: unknown field `extra`")
        );
    }

    #[test]
    fn missing_field_is_schema() {
        let err = parse::<Sample>("version: 1\n", "mazo.yaml").unwrap_err();
        assert_eq!(err.code, codes::SCHEMA);
        assert!(err.message.contains("missing field `stacks`"));
    }

    #[test]
    fn wrong_shape_is_schema() {
        let err = parse::<Sample>("version: 1\nstacks: rust\n", "mazo.yaml").unwrap_err();
        assert_eq!(err.code, codes::SCHEMA);
        assert!(err.message.contains("expected sequence start"));
    }

    #[test]
    fn syntax_error_is_yaml_syntax() {
        let err = parse::<Sample>("version: 1\nstacks: [rust\n", "mazo.yaml").unwrap_err();
        assert_eq!(err.code, codes::YAML_SYNTAX);
        assert!(err.message.starts_with("mazo.yaml:2:9:"));
    }

    #[test]
    fn duplicate_key_is_schema() {
        let err = parse::<Sample>(
            "version: 1\nstacks: [rust]\nstacks: [flutter]\n",
            "mazo.yaml",
        )
        .unwrap_err();
        assert_eq!(err.code, codes::SCHEMA);
        assert!(err.message.contains("duplicate mapping key"));
    }

    #[test]
    fn empty_input_fails() {
        let err = parse::<Sample>("", "mazo.yaml").unwrap_err();
        assert!(matches!(err.code, codes::YAML_SYNTAX | codes::SCHEMA));
    }
}
