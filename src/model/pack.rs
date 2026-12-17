//! Pack manifest model and schema validation.

use std::collections::HashSet;
use std::fmt;

use indexmap::IndexMap;
use semver::{Version, VersionReq};
use serde::Deserialize;

use crate::issue::{Issue, codes};
use crate::model::ids::{MAX_ID_LEN, is_valid_id};
use crate::model::{check_run, check_single_line, check_token};

pub const MAX_TITLE_LEN: usize = 48;
pub const MAX_DESCRIPTION_LEN: usize = 140;
pub const MAX_TAGS: usize = 8;
pub const MAX_TAG_LEN: usize = 24;
pub const MAX_TOOLS: usize = 20;
pub const MAX_WHY_LEN: usize = 120;
pub const MAX_COMMANDS: usize = 30;
pub const MAX_DESC_LEN: usize = 100;
pub const MAX_RULES: usize = 12;
pub const MAX_RULE_LEN: usize = 200;
pub const MAX_DOCS: usize = 12;
pub const MAX_SUMMARY_LEN: usize = 120;
/// Soft limit for a documentation body; larger bodies produce a warning.
pub const DOC_LARGE_BYTES: usize = 12 * 1024;

/// Pack category (`language`, `backend`, `mobile`, ...).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Category {
    Language,
    Backend,
    Frontend,
    Mobile,
    Cli,
    Tui,
    Database,
    Infra,
    Tooling,
}

impl Category {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Language => "language",
            Self::Backend => "backend",
            Self::Frontend => "frontend",
            Self::Mobile => "mobile",
            Self::Cli => "cli",
            Self::Tui => "tui",
            Self::Database => "database",
            Self::Infra => "infra",
            Self::Tooling => "tooling",
        }
    }
}

impl fmt::Display for Category {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A tool required by a pack.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToolSpec {
    /// Binary name when it differs from the map key.
    pub bin: Option<String>,
    /// Semver requirement, for example `>=1.85`.
    pub version: Option<String>,
    /// One-line reason the tool is needed.
    pub why: String,
    /// Install command per package manager.
    #[serde(default)]
    pub install: IndexMap<String, String>,
}

/// A runnable recipe declared by a pack or by the project.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommandSpec {
    pub desc: String,
    pub run: String,
}

/// A documentation topic: either an external file or an inline body.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DocSpec {
    pub id: String,
    pub summary: String,
    pub file: Option<String>,
    pub body: Option<String>,
}

/// Parsed `pack.yaml`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackManifest {
    pub id: String,
    pub version: String,
    pub title: String,
    pub category: Category,
    pub description: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub tools: IndexMap<String, ToolSpec>,
    #[serde(default)]
    pub commands: IndexMap<String, CommandSpec>,
    #[serde(default)]
    pub rules: Vec<String>,
    #[serde(default)]
    pub docs: Vec<DocSpec>,
}

impl PackManifest {
    /// Validate schema rules (types are already enforced by serde).
    /// Collects every issue instead of stopping at the first one.
    #[must_use]
    pub fn validate(&self, file: &str) -> Vec<Issue> {
        let mut issues = Vec::new();
        if !is_valid_id(&self.id) {
            issues.push(
                Issue::error(
                    codes::SCHEMA,
                    format!(
                        "invalid pack id `{}` (kebab-case, max {MAX_ID_LEN} chars)",
                        self.id
                    ),
                )
                .at(file, "id"),
            );
        }
        if let Err(err) = Version::parse(&self.version) {
            issues.push(
                Issue::error(
                    codes::SCHEMA,
                    format!("invalid semver version `{}`: {err}", self.version),
                )
                .at(file, "version"),
            );
        }
        check_single_line(
            &mut issues,
            file,
            "title",
            "title",
            &self.title,
            MAX_TITLE_LEN,
        );
        check_single_line(
            &mut issues,
            file,
            "description",
            "description",
            &self.description,
            MAX_DESCRIPTION_LEN,
        );

        if self.tags.len() > MAX_TAGS {
            issues.push(
                Issue::error(
                    codes::SCHEMA,
                    format!("too many tags ({}; max {MAX_TAGS})", self.tags.len()),
                )
                .at(file, "tags"),
            );
        }
        for (index, tag) in self.tags.iter().enumerate() {
            check_single_line(
                &mut issues,
                file,
                &format!("tags[{index}]"),
                "tag",
                tag,
                MAX_TAG_LEN,
            );
        }

        if self.tools.len() > MAX_TOOLS {
            issues.push(
                Issue::error(
                    codes::SCHEMA,
                    format!("too many tools ({}; max {MAX_TOOLS})", self.tools.len()),
                )
                .at(file, "tools"),
            );
        }
        for (name, spec) in &self.tools {
            let base = format!("tools.{name}");
            if !is_valid_id(name) {
                issues.push(
                    Issue::error(
                        codes::SCHEMA,
                        format!("invalid tool name `{name}` (kebab-case, max {MAX_ID_LEN} chars)"),
                    )
                    .at(file, base.clone()),
                );
            }
            if let Some(bin) = &spec.bin {
                check_token(&mut issues, file, &format!("{base}.bin"), "bin", bin, 64);
            }
            if let Some(requirement) = &spec.version
                && let Err(err) = VersionReq::parse(requirement)
            {
                issues.push(
                    Issue::error(
                        codes::SCHEMA,
                        format!("invalid version requirement `{requirement}`: {err}"),
                    )
                    .at(file, format!("{base}.version")),
                );
            }
            check_single_line(
                &mut issues,
                file,
                &format!("{base}.why"),
                "why",
                &spec.why,
                MAX_WHY_LEN,
            );
            for (manager, command) in &spec.install {
                let path = format!("{base}.install.{manager}");
                check_token(&mut issues, file, &path, "install manager", manager, 32);
                if command.trim().is_empty() {
                    issues.push(
                        Issue::error(codes::SCHEMA, "install command must not be empty")
                            .at(file, &path),
                    );
                } else if command.contains('\n') || command.contains('\r') {
                    issues.push(
                        Issue::error(codes::SCHEMA, "install command must be a single line")
                            .at(file, &path),
                    );
                }
            }
        }

        if self.commands.len() > MAX_COMMANDS {
            issues.push(
                Issue::error(
                    codes::SCHEMA,
                    format!(
                        "too many commands ({}; max {MAX_COMMANDS})",
                        self.commands.len()
                    ),
                )
                .at(file, "commands"),
            );
        }
        for (id, spec) in &self.commands {
            let base = format!("commands.{id}");
            if !is_valid_id(id) {
                issues.push(
                    Issue::error(
                        codes::SCHEMA,
                        format!("invalid command id `{id}` (kebab-case, max {MAX_ID_LEN} chars)"),
                    )
                    .at(file, base.clone()),
                );
            }
            check_single_line(
                &mut issues,
                file,
                &format!("{base}.desc"),
                "desc",
                &spec.desc,
                MAX_DESC_LEN,
            );
            check_run(&mut issues, file, &format!("{base}.run"), "run", &spec.run);
        }

        if self.rules.len() > MAX_RULES {
            issues.push(
                Issue::error(
                    codes::SCHEMA,
                    format!("too many rules ({}; max {MAX_RULES})", self.rules.len()),
                )
                .at(file, "rules"),
            );
        }
        for (index, rule) in self.rules.iter().enumerate() {
            check_single_line(
                &mut issues,
                file,
                &format!("rules[{index}]"),
                "rule",
                rule,
                MAX_RULE_LEN,
            );
        }

        if self.docs.len() > MAX_DOCS {
            issues.push(
                Issue::error(
                    codes::SCHEMA,
                    format!("too many docs ({}; max {MAX_DOCS})", self.docs.len()),
                )
                .at(file, "docs"),
            );
        }
        let mut seen_ids: HashSet<&str> = HashSet::new();
        for (index, doc) in self.docs.iter().enumerate() {
            let base = format!("docs[{index}]");
            if !is_valid_id(&doc.id) {
                issues.push(
                    Issue::error(
                        codes::SCHEMA,
                        format!(
                            "invalid doc id `{}` (kebab-case, max {MAX_ID_LEN} chars)",
                            doc.id
                        ),
                    )
                    .at(file, format!("{base}.id")),
                );
            }
            if !seen_ids.insert(doc.id.as_str()) {
                issues.push(
                    Issue::error(codes::SCHEMA, format!("duplicate doc id `{}`", doc.id))
                        .at(file, format!("{base}.id")),
                );
            }
            check_single_line(
                &mut issues,
                file,
                &format!("{base}.summary"),
                "summary",
                &doc.summary,
                MAX_SUMMARY_LEN,
            );
            match (&doc.file, &doc.body) {
                (None, None) => issues.push(
                    Issue::error(
                        codes::SCHEMA,
                        "documentation topic needs either `file` or `body`",
                    )
                    .at(file, base),
                ),
                (Some(_), Some(_)) => issues.push(
                    Issue::error(
                        codes::SCHEMA,
                        "documentation topic cannot set both `file` and `body`",
                    )
                    .at(file, base),
                ),
                (Some(rel), None) => {
                    if !crate::model::is_safe_rel_path(rel) {
                        issues.push(
                            Issue::error(
                                codes::SCHEMA,
                                format!(
                                    "invalid doc file path `{rel}` (relative path inside the pack, no `..`)"
                                ),
                            )
                            .at(file, format!("{base}.file")),
                        );
                    }
                }
                (None, Some(body)) => {
                    if body.trim().is_empty() {
                        issues.push(
                            Issue::error(codes::SCHEMA, "documentation body must not be empty")
                                .at(file, format!("{base}.body")),
                        );
                    }
                }
            }
        }
        issues
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::issue::Severity;
    use crate::yaml;

    fn parse(yaml_text: &str) -> PackManifest {
        yaml::parse(yaml_text, "pack.yaml").expect("manifest must parse")
    }

    fn minimal() -> PackManifest {
        parse("id: demo\nversion: 1.0.0\ntitle: Demo\ncategory: tooling\ndescription: Demo pack.\n")
    }

    fn has_error_at(manifest: &PackManifest, path: &str) -> bool {
        manifest
            .validate("pack.yaml")
            .iter()
            .any(|issue| issue.severity == Severity::Error && issue.path.as_deref() == Some(path))
    }

    fn header() -> String {
        String::from(
            "id: demo\nversion: 1.0.0\ntitle: Demo\ncategory: tooling\ndescription: Demo pack.\n",
        )
    }

    #[test]
    fn minimal_and_full_manifests_are_valid() {
        assert_eq!(minimal().validate("pack.yaml"), Vec::new());
        let full = parse(
            r#"
id: full
version: 2.3.4
title: Full pack
category: backend
description: A complete manifest.
tags: [one, two]
tools:
  tool-a:
    bin: real-a
    version: ">=1.2"
    why: Do things.
    install:
      mise: mise use -g a@latest
commands:
  run:
    desc: Run it.
    run: echo run
rules:
  - One rule.
docs:
  - id: inline
    summary: Inline doc.
    body: |
      # Inline
  - id: external
    summary: External doc.
    file: docs/external.md
"#,
        );
        let issues = full.validate("pack.yaml");
        assert_eq!(issues, Vec::new(), "{issues:?}");
    }

    #[test]
    fn rejects_invalid_identity_version_and_text_fields() {
        let bad_id =
            parse("id: Demo\nversion: 1.0.0\ntitle: Demo\ncategory: tooling\ndescription: Demo.\n");
        assert!(has_error_at(&bad_id, "id"));

        let bad_version =
            parse("id: demo\nversion: 1.0\ntitle: Demo\ncategory: tooling\ndescription: Demo.\n");
        assert!(has_error_at(&bad_version, "version"));

        let empty_title =
            parse("id: demo\nversion: 1.0.0\ntitle: \"\"\ncategory: tooling\ndescription: Demo.\n");
        assert!(has_error_at(&empty_title, "title"));

        let long_title = parse(&format!(
            "id: demo\nversion: 1.0.0\ntitle: {}\ncategory: tooling\ndescription: Demo.\n",
            "x".repeat(MAX_TITLE_LEN + 1)
        ));
        assert!(has_error_at(&long_title, "title"));

        let long_description = parse(&format!(
            "id: demo\nversion: 1.0.0\ntitle: Demo\ncategory: tooling\ndescription: {}\n",
            "y".repeat(MAX_DESCRIPTION_LEN + 1)
        ));
        assert!(has_error_at(&long_description, "description"));

        let multiline = parse(
            "id: demo\nversion: 1.0.0\ntitle: Demo\ncategory: tooling\ndescription: \"line one\\nline two\"\n",
        );
        assert!(has_error_at(&multiline, "description"));
    }

    #[test]
    fn rejects_too_many_or_invalid_tags() {
        let long_tag = parse(&format!(
            "{}tags: [{}]\n",
            header(),
            "t".repeat(MAX_TAG_LEN + 1)
        ));
        assert!(has_error_at(&long_tag, "tags[0]"));

        let too_many = parse(&format!("{}tags: [a, b, c, d, e, f, g, h, i]\n", header()));
        assert!(has_error_at(&too_many, "tags"));

        let empty_tag = parse(&format!("{}tags: [\"\"]\n", header()));
        assert!(has_error_at(&empty_tag, "tags[0]"));
    }

    #[test]
    fn validates_tool_specs() {
        let invalid_name = parse(
            "id: demo\nversion: 1.0.0\ntitle: Demo\ncategory: tooling\ndescription: Demo.\ntools:\n  Bad_Name:\n    why: Do things.\n",
        );
        assert!(has_error_at(&invalid_name, "tools.Bad_Name"));

        let bad_bin = parse(
            "id: demo\nversion: 1.0.0\ntitle: Demo\ncategory: tooling\ndescription: Demo.\ntools:\n  cargo:\n    bin: \"cargo build\"\n    why: Do things.\n",
        );
        assert!(has_error_at(&bad_bin, "tools.cargo.bin"));

        let bad_req = parse(
            "id: demo\nversion: 1.0.0\ntitle: Demo\ncategory: tooling\ndescription: Demo.\ntools:\n  cargo:\n    version: \">=abc\"\n    why: Do things.\n",
        );
        assert!(has_error_at(&bad_req, "tools.cargo.version"));

        let bad_why = parse(&format!(
            "id: demo\nversion: 1.0.0\ntitle: Demo\ncategory: tooling\ndescription: Demo.\ntools:\n  cargo:\n    why: {}\n",
            "w".repeat(MAX_WHY_LEN + 1)
        ));
        assert!(has_error_at(&bad_why, "tools.cargo.why"));

        let bad_install = parse(
            "id: demo\nversion: 1.0.0\ntitle: Demo\ncategory: tooling\ndescription: Demo.\ntools:\n  cargo:\n    why: Do things.\n    install:\n      \"bad manager\": \"\"\n",
        );
        assert!(has_error_at(
            &bad_install,
            "tools.cargo.install.bad manager"
        ));
    }

    #[test]
    fn enforces_tool_and_command_count_limits() {
        let mut yaml = header();
        yaml.push_str("tools:\n");
        for index in 0..=MAX_TOOLS {
            yaml.push_str(&format!("  tool-{index}:\n    why: Do things.\n"));
        }
        assert!(has_error_at(&parse(&yaml), "tools"));

        let mut yaml = header();
        yaml.push_str("commands:\n");
        for index in 0..=MAX_COMMANDS {
            yaml.push_str(&format!(
                "  cmd-{index}:\n    desc: Run command {index}.\n    run: echo {index}\n"
            ));
        }
        assert!(has_error_at(&parse(&yaml), "commands"));
    }

    #[test]
    fn validates_commands() {
        let bad_id = parse(&format!(
            "{}commands:\n  Bad:\n    desc: Desc.\n    run: echo hi\n",
            header()
        ));
        assert!(has_error_at(&bad_id, "commands.Bad"));

        let long_desc = parse(&format!(
            "{}commands:\n  build:\n    desc: {}\n    run: echo hi\n",
            header(),
            "d".repeat(MAX_DESC_LEN + 1)
        ));
        assert!(has_error_at(&long_desc, "commands.build.desc"));

        let empty_run = parse(&format!(
            "{}commands:\n  build:\n    desc: Desc.\n    run: \"   \"\n",
            header()
        ));
        assert!(has_error_at(&empty_run, "commands.build.run"));

        let multiline_run = parse(&format!(
            "{}commands:\n  build:\n    desc: Desc.\n    run: \"echo one\\necho two\"\n",
            header()
        ));
        assert!(has_error_at(&multiline_run, "commands.build.run"));
    }

    #[test]
    fn validates_rules() {
        let long_rule = parse(&format!(
            "{}rules:\n  - \"{}\"\n",
            header(),
            "r".repeat(MAX_RULE_LEN + 1)
        ));
        assert!(has_error_at(&long_rule, "rules[0]"));

        let mut yaml = header();
        yaml.push_str("rules:\n");
        for index in 0..=MAX_RULES {
            yaml.push_str(&format!("  - Rule number {index}.\n"));
        }
        assert!(has_error_at(&parse(&yaml), "rules"));
    }

    #[test]
    fn validates_docs() {
        let bad_id = parse(&format!(
            "{}docs:\n  - id: Bad\n    summary: Summary.\n    body: |\n      # Doc\n",
            header()
        ));
        assert!(has_error_at(&bad_id, "docs[0].id"));

        let duplicate = parse(&format!(
            "{}docs:\n  - id: same\n    summary: One.\n    body: |\n      # One\n  - id: same\n    summary: Two.\n    body: |\n      # Two\n",
            header()
        ));
        assert!(has_error_at(&duplicate, "docs[1].id"));

        let neither = parse(&format!(
            "{}docs:\n  - id: empty\n    summary: Summary.\n",
            header()
        ));
        assert!(has_error_at(&neither, "docs[0]"));

        let both = parse(&format!(
            "{}docs:\n  - id: both\n    summary: Summary.\n    file: docs/a.md\n    body: |\n      # Doc\n",
            header()
        ));
        assert!(has_error_at(&both, "docs[0]"));

        let unsafe_path = parse(&format!(
            "{}docs:\n  - id: sneaky\n    summary: Summary.\n    file: ../outside.md\n",
            header()
        ));
        assert!(has_error_at(&unsafe_path, "docs[0].file"));

        let empty_body = parse(&format!(
            "{}docs:\n  - id: blank\n    summary: Summary.\n    body: \"   \"\n",
            header()
        ));
        assert!(has_error_at(&empty_body, "docs[0].body"));

        let long_summary = parse(&format!(
            "{}docs:\n  - id: long\n    summary: {}\n    body: |\n      # Doc\n",
            header(),
            "s".repeat(MAX_SUMMARY_LEN + 1)
        ));
        assert!(has_error_at(&long_summary, "docs[0].summary"));

        let mut yaml = header();
        yaml.push_str("docs:\n");
        for index in 0..=MAX_DOCS {
            yaml.push_str(&format!(
                "  - id: doc-{index}\n    summary: Summary {index}.\n    body: |\n      # Doc {index}\n"
            ));
        }
        assert!(has_error_at(&parse(&yaml), "docs"));
    }

    #[test]
    fn invalid_enum_values_are_schema_errors() {
        let err = yaml::parse::<PackManifest>(
            "id: demo\nversion: 1.0.0\ntitle: Demo\ncategory: nope\ndescription: Demo.\n",
            "pack.yaml",
        )
        .unwrap_err();
        assert_eq!(err.code, codes::SCHEMA);
    }
}
