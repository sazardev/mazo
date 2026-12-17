//! Diagnostics and `mazo validate` renderers.

use serde::Serialize;

use crate::issue::{Issue, Severity};
use crate::model::resolved::ResolvedStack;
use crate::render::json_line;

/// Render one issue:
///
/// ```text
/// error[unknown-pack]: message (mazo.yaml: stacks[1])
///   help: suggestion
/// ```
#[must_use]
pub fn render_issue(issue: &Issue) -> String {
    let mut out = format!(
        "{}[{}]: {}",
        issue.severity.as_str(),
        issue.code,
        issue.message
    );
    let location = match (&issue.file, &issue.path) {
        (Some(file), Some(path)) => Some(format!("{file}: {path}")),
        (Some(file), None) => Some(file.clone()),
        (None, Some(path)) => Some(path.clone()),
        (None, None) => None,
    };
    if let Some(location) = location {
        let embedded = issue
            .file
            .as_ref()
            .is_some_and(|file| issue.message.starts_with(&format!("{file}:")));
        if !embedded {
            out.push_str(&format!(" ({location})"));
        }
    }
    if let Some(help) = &issue.help {
        out.push_str(&format!("\n  help: {help}"));
    }
    out.push('\n');
    out
}

/// Render several issues back to back.
#[must_use]
pub fn render_issues(issues: &[Issue]) -> String {
    let mut out = String::new();
    for issue in issues {
        out.push_str(&render_issue(issue));
    }
    out
}

/// `1 error, 2 warnings (mazo.yaml)` line (with trailing newline).
#[must_use]
pub fn render_summary(issues: &[Issue], label: &str) -> String {
    let errors = issues
        .iter()
        .filter(|issue| issue.severity == Severity::Error)
        .count();
    let warnings = issues.len() - errors;
    format!(
        "{}, {} ({label})\n",
        count(errors, "error"),
        count(warnings, "warning")
    )
}

/// `ok: mazo.yaml (2 packs, 10 commands, 5 topics)` line.
#[must_use]
pub fn render_ok(label: &str, resolved: &ResolvedStack) -> String {
    format!(
        "ok: {label} ({}, {}, {})\n",
        count(resolved.packs.len(), "pack"),
        count(resolved.commands.len(), "command"),
        count(resolved.docs.len(), "topic")
    )
}

#[derive(Serialize)]
struct ValidateJson<'a> {
    ok: bool,
    project: &'a str,
    packs: &'a [String],
    issues: Vec<IssueJson<'a>>,
}

#[derive(Serialize)]
struct IssueJson<'a> {
    severity: &'a str,
    code: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    file: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    path: Option<&'a str>,
    message: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    help: Option<&'a str>,
}

/// Compact JSON for `validate --json`. Returns `(json_line, ok)`.
#[must_use]
pub fn render_json(project_label: &str, pack_ids: &[String], issues: &[Issue]) -> (String, bool) {
    let ok = !issues.iter().any(Issue::is_error);
    let json = ValidateJson {
        ok,
        project: project_label,
        packs: pack_ids,
        issues: issues
            .iter()
            .map(|issue| IssueJson {
                severity: issue.severity.as_str(),
                code: issue.code,
                file: issue.file.as_deref(),
                path: issue.path.as_deref(),
                message: &issue.message,
                help: issue.help.as_deref(),
            })
            .collect(),
    };
    (json_line(&json), ok)
}

fn count(number: usize, singular: &str) -> String {
    let suffix = if number == 1 { "" } else { "s" };
    format!("{number} {singular}{suffix}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::issue::codes;
    use crate::model::pack::Category;
    use crate::model::resolved::ResolvedPack;
    use semver::Version;

    #[test]
    fn renders_issue_with_location_and_help() {
        let issue = Issue::error(
            codes::UNKNOWN_PACK,
            "pack `rustx` is not one of the available packs",
        )
        .at("mazo.yaml", "stacks[1]")
        .with_help("available packs: flutter, postgres, rust, typescript");
        assert_eq!(
            render_issue(&issue),
            "error[unknown-pack]: pack `rustx` is not one of the available packs (mazo.yaml: stacks[1])\n  help: available packs: flutter, postgres, rust, typescript\n"
        );
    }

    #[test]
    fn does_not_repeat_file_already_embedded_in_message() {
        let issue = Issue::error(
            codes::SCHEMA,
            "mazo.yaml:3:1: unknown field `extra`, expected `version`",
        )
        .with_file("mazo.yaml");
        assert_eq!(
            render_issue(&issue),
            "error[schema]: mazo.yaml:3:1: unknown field `extra`, expected `version`\n"
        );
    }

    #[test]
    fn renders_issue_without_location() {
        let issue = Issue::warning(codes::UNUSED_VAR, "variable `x` is defined but never used");
        assert_eq!(
            render_issue(&issue),
            "warning[unused-var]: variable `x` is defined but never used\n"
        );
    }

    #[test]
    fn summary_pluralizes() {
        let issues = vec![
            Issue::error(codes::SCHEMA, "a"),
            Issue::warning(codes::UNUSED_VAR, "b"),
            Issue::warning(codes::UNUSED_VAR, "c"),
        ];
        assert_eq!(
            render_summary(&issues, "mazo.yaml"),
            "1 error, 2 warnings (mazo.yaml)\n"
        );
        assert_eq!(
            render_summary(&[], "mazo.yaml"),
            "0 errors, 0 warnings (mazo.yaml)\n"
        );
        assert_eq!(
            render_summary(&[Issue::error(codes::SCHEMA, "a")], "mazo.yaml"),
            "1 error, 0 warnings (mazo.yaml)\n"
        );
    }

    #[test]
    fn ok_line_counts() {
        let version = Version::parse("1.0.0").unwrap();
        let resolved = ResolvedStack {
            packs: vec![
                ResolvedPack {
                    id: "rust".into(),
                    version: version.clone(),
                    title: "Rust".into(),
                    category: Category::Language,
                    description: "Rust.".into(),
                },
                ResolvedPack {
                    id: "postgres".into(),
                    version,
                    title: "PostgreSQL".into(),
                    category: Category::Database,
                    description: "Postgres.".into(),
                },
            ],
            vars: indexmap::IndexMap::new(),
            tools: vec![],
            commands: vec![],
            rules: vec![],
            docs: vec![],
            warnings: vec![],
        };
        assert_eq!(
            render_ok("mazo.yaml", &resolved),
            "ok: mazo.yaml (2 packs, 0 commands, 0 topics)\n"
        );
    }

    #[test]
    fn json_shape_and_ok_flag() {
        let packs = vec!["rust".to_string()];
        let (json, ok) = render_json("mazo.yaml", &packs, &[]);
        assert!(ok);
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(value["ok"], true);
        assert_eq!(value["project"], "mazo.yaml");
        assert_eq!(value["packs"][0], "rust");
        assert_eq!(value["issues"].as_array().unwrap().len(), 0);

        let issues = vec![Issue::warning(codes::UNUSED_VAR, "unused").at("mazo.yaml", "vars.x")];
        let (json, ok) = render_json("mazo.yaml", &packs, &issues);
        assert!(ok, "warnings do not make ok false");
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(value["issues"][0]["severity"], "warning");
        assert_eq!(value["issues"][0]["path"], "vars.x");
        assert!(value["issues"][0].get("help").is_none());

        let failure = vec![Issue::error(codes::SCHEMA, "bad").at("mazo.yaml", "version")];
        let (json, ok) = render_json("mazo.yaml", &[], &failure);
        assert!(!ok);
        assert!(json.contains("\"ok\":false"));
    }
}
