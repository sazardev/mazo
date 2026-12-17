//! Data model: project file, pack manifests, resolved stack and shared helpers.

pub mod ids;
pub mod pack;
pub mod project;
pub mod resolved;

use crate::issue::{Issue, codes};

/// Whether `path` is a safe relative POSIX path inside a pack or project
/// (non-empty, no leading `/`, no `\`, no `.`/`..`/empty segments, no control
/// characters).
#[must_use]
pub fn is_safe_rel_path(path: &str) -> bool {
    if path.is_empty() || path.starts_with('/') || path.contains('\\') {
        return false;
    }
    if path.chars().any(char::is_control) {
        return false;
    }
    path.split('/')
        .all(|segment| !segment.is_empty() && segment != "." && segment != "..")
}

/// Validate a short single-line text field (non-empty, no newlines, max chars).
pub(crate) fn check_single_line(
    issues: &mut Vec<Issue>,
    file: &str,
    path: &str,
    label: &str,
    value: &str,
    max_chars: usize,
) {
    let chars = value.chars().count();
    if value.trim().is_empty() {
        issues
            .push(Issue::error(codes::SCHEMA, format!("{label} must not be empty")).at(file, path));
    } else if value.contains('\n') || value.contains('\r') {
        issues.push(
            Issue::error(codes::SCHEMA, format!("{label} must be a single line")).at(file, path),
        );
    } else if chars > max_chars {
        issues.push(
            Issue::error(
                codes::SCHEMA,
                format!("{label} is {chars} characters long (max {max_chars})"),
            )
            .at(file, path),
        );
    }
}

/// Validate a shell recipe template: non-empty and single line.
pub(crate) fn check_run(issues: &mut Vec<Issue>, file: &str, path: &str, label: &str, run: &str) {
    if run.trim().is_empty() {
        issues
            .push(Issue::error(codes::SCHEMA, format!("{label} must not be empty")).at(file, path));
    } else if run.contains('\n') || run.contains('\r') {
        issues.push(
            Issue::error(codes::SCHEMA, format!("{label} must be a single line")).at(file, path),
        );
    }
}

/// Validate a short token without whitespace (binary names, manager keys).
pub(crate) fn check_token(
    issues: &mut Vec<Issue>,
    file: &str,
    path: &str,
    label: &str,
    value: &str,
    max_chars: usize,
) {
    let chars = value.chars().count();
    if value.trim().is_empty() {
        issues
            .push(Issue::error(codes::SCHEMA, format!("{label} must not be empty")).at(file, path));
    } else if value.chars().any(char::is_whitespace) {
        issues.push(
            Issue::error(
                codes::SCHEMA,
                format!("{label} must not contain whitespace"),
            )
            .at(file, path),
        );
    } else if chars > max_chars {
        issues.push(
            Issue::error(
                codes::SCHEMA,
                format!("{label} is {chars} characters long (max {max_chars})"),
            )
            .at(file, path),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::is_safe_rel_path;

    #[test]
    fn accepts_safe_relative_paths() {
        for path in ["docs/errors.md", "a.md", "docs/sub/x.md", "docs/a b.md"] {
            assert!(is_safe_rel_path(path), "{path} should be safe");
        }
    }

    #[test]
    fn rejects_unsafe_paths() {
        for path in [
            "",
            "/etc/passwd",
            "../x.md",
            "docs/../x.md",
            "docs//x.md",
            "docs/",
            "./docs/x.md",
            "docs\\x.md",
            "docs/\n.md",
        ] {
            assert!(!is_safe_rel_path(path), "{path:?} should be unsafe");
        }
    }
}
