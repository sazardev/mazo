//! Diagnostics shared by every module.
//!
//! Every user-facing failure is expressed as an [`Issue`]. Issue codes are a
//! stable API: tests assert them, so renaming one is a breaking change.

/// Severity of an issue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

impl Severity {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warning => "warning",
        }
    }
}

/// Stable diagnostic codes.
pub mod codes {
    pub const YAML_SYNTAX: &str = "yaml-syntax";
    pub const SCHEMA: &str = "schema";
    pub const DOC_IO: &str = "doc-io";
    pub const DOC_LARGE: &str = "doc-large";
    pub const UNKNOWN_PACK: &str = "unknown-pack";
    pub const DUPLICATE_STACK: &str = "duplicate-stack";
    pub const COMMAND_CONFLICT: &str = "command-conflict";
    pub const OVERRIDE_UNKNOWN: &str = "override-unknown";
    pub const OVERRIDE_EMPTY: &str = "override-empty";
    pub const COMMAND_COLLISION: &str = "command-collision";
    pub const UNKNOWN_VAR: &str = "unknown-var";
    pub const BAD_PLACEHOLDER: &str = "bad-placeholder";
    pub const UNUSED_VAR: &str = "unused-var";
    pub const TOOL_REDECLARED: &str = "tool-redeclared";
    pub const IO: &str = "io";
    pub const PROJECT_NOT_FOUND: &str = "project-not-found";
    pub const UNKNOWN_TOPIC: &str = "unknown-topic";
    pub const AMBIGUOUS_TOPIC: &str = "ambiguous-topic";
    pub const UNKNOWN_COMMAND: &str = "unknown-command";
    pub const LOCK_STALE: &str = "lock-stale";
}

/// One diagnostic (error or warning) with optional origin and help.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    pub severity: Severity,
    pub code: &'static str,
    pub file: Option<String>,
    pub path: Option<String>,
    pub message: String,
    pub help: Option<String>,
}

impl Issue {
    pub fn error(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Error,
            code,
            file: None,
            path: None,
            message: message.into(),
            help: None,
        }
    }

    pub fn warning(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Warning,
            code,
            file: None,
            path: None,
            message: message.into(),
            help: None,
        }
    }

    #[must_use]
    pub fn at(mut self, file: impl Into<String>, path: impl Into<String>) -> Self {
        self.file = Some(file.into());
        self.path = Some(path.into());
        self
    }

    #[must_use]
    pub fn with_file(mut self, file: impl Into<String>) -> Self {
        self.file = Some(file.into());
        self
    }

    #[must_use]
    pub fn with_help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    #[must_use]
    pub fn is_error(&self) -> bool {
        self.severity == Severity::Error
    }
}

/// A non-empty collection of issues that aborts the current operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    pub issues: Vec<Issue>,
}

impl Failure {
    #[must_use]
    pub fn new(issues: Vec<Issue>) -> Self {
        Self { issues }
    }

    #[must_use]
    pub fn single(issue: Issue) -> Self {
        Self {
            issues: vec![issue],
        }
    }
}

impl From<Issue> for Failure {
    fn from(issue: Issue) -> Self {
        Self::single(issue)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builders_set_severity_and_fields() {
        let err = Issue::error(codes::SCHEMA, "bad field")
            .at("mazo.yaml", "stacks[0]")
            .with_help("fix it");
        assert!(err.is_error());
        assert_eq!(err.severity, Severity::Error);
        assert_eq!(err.file.as_deref(), Some("mazo.yaml"));
        assert_eq!(err.path.as_deref(), Some("stacks[0]"));
        assert_eq!(err.help.as_deref(), Some("fix it"));

        let warn = Issue::warning(codes::UNUSED_VAR, "unused");
        assert!(!warn.is_error());
        assert_eq!(warn.severity.as_str(), "warning");
    }

    #[test]
    fn failure_from_issue() {
        let failure: Failure = Issue::error(codes::IO, "boom").into();
        assert_eq!(failure.issues.len(), 1);
        assert_eq!(failure.issues[0].code, codes::IO);
    }
}
