//! Project file (`mazo.yaml`) model and schema validation.

use std::collections::HashSet;

use indexmap::IndexMap;
use serde::Deserialize;

use crate::issue::{Issue, codes};
use crate::model::ids::{MAX_ID_LEN, is_valid_id, is_valid_var_name};
use crate::model::pack::{CommandSpec, MAX_DESC_LEN};
use crate::model::{check_run, check_single_line};

pub const DEFAULT_AGENT_BUDGET: u32 = 120;
pub const MIN_AGENT_BUDGET: u32 = 20;
pub const MAX_AGENT_BUDGET: u32 = 500;

/// Supported agent targets (used by `sync` from F2 onwards).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
pub enum AgentTarget {
    #[serde(rename = "opencode")]
    OpenCode,
    #[serde(rename = "claude")]
    Claude,
    #[serde(rename = "codex")]
    Codex,
}

impl AgentTarget {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::OpenCode => "opencode",
            Self::Claude => "claude",
            Self::Codex => "codex",
        }
    }
}

/// Language for generated agent surfaces. Only `en` exists in F0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Deserialize)]
pub enum Lang {
    #[default]
    #[serde(rename = "en")]
    En,
}

/// Agent-related configuration. Validated from F0, consumed by `sync` in F2.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct AgentConfig {
    pub targets: Vec<AgentTarget>,
    pub budget: u32,
    pub lang: Lang,
}

impl Default for AgentConfig {
    fn default() -> Self {
        Self {
            targets: vec![
                AgentTarget::OpenCode,
                AgentTarget::Claude,
                AgentTarget::Codex,
            ],
            budget: DEFAULT_AGENT_BUDGET,
            lang: Lang::En,
        }
    }
}

/// Replacement for a pack command.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OverrideCommand {
    pub run: Option<String>,
    pub desc: Option<String>,
}

/// Overrides block of `mazo.yaml`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Overrides {
    pub commands: IndexMap<String, OverrideCommand>,
}

/// Parsed `mazo.yaml`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectFile {
    pub version: u32,
    pub stacks: Vec<String>,
    #[serde(default)]
    pub vars: IndexMap<String, String>,
    #[serde(default)]
    pub agent: AgentConfig,
    #[serde(default)]
    pub commands: IndexMap<String, CommandSpec>,
    #[serde(default)]
    pub overrides: Overrides,
}

impl ProjectFile {
    /// Validate schema rules (types are already enforced by serde).
    #[must_use]
    pub fn validate(&self, file: &str) -> Vec<Issue> {
        let mut issues = Vec::new();
        if self.version != 1 {
            issues.push(
                Issue::error(
                    codes::SCHEMA,
                    format!("unsupported project version {} (expected 1)", self.version),
                )
                .at(file, "version"),
            );
        }

        if self.stacks.is_empty() {
            issues.push(
                Issue::error(codes::SCHEMA, "at least one stack is required").at(file, "stacks"),
            );
        }
        let mut seen_stacks: HashSet<&str> = HashSet::new();
        for (index, id) in self.stacks.iter().enumerate() {
            let path = format!("stacks[{index}]");
            if !is_valid_id(id) {
                issues.push(
                    Issue::error(
                        codes::SCHEMA,
                        format!("invalid pack id `{id}` (kebab-case, max {MAX_ID_LEN} chars)"),
                    )
                    .at(file, path),
                );
                continue;
            }
            if !seen_stacks.insert(id.as_str()) {
                issues.push(
                    Issue::error(
                        codes::DUPLICATE_STACK,
                        format!("pack `{id}` is listed more than once"),
                    )
                    .at(file, path)
                    .with_help("remove the duplicate entry"),
                );
            }
        }

        for name in self.vars.keys() {
            if !is_valid_var_name(name) {
                issues.push(
                    Issue::error(
                        codes::SCHEMA,
                        format!(
                            "invalid variable name `{name}` (lowercase letters, digits, `_` or `-`; max {MAX_ID_LEN} chars)"
                        ),
                    )
                    .at(file, format!("vars.{name}")),
                );
            }
        }

        if self.agent.targets.is_empty() {
            issues.push(
                Issue::error(
                    codes::SCHEMA,
                    "at least one agent target is required (opencode, claude, codex)",
                )
                .at(file, "agent.targets"),
            );
        }
        let mut seen_targets: HashSet<AgentTarget> = HashSet::new();
        for target in &self.agent.targets {
            if !seen_targets.insert(*target) {
                issues.push(
                    Issue::error(
                        codes::SCHEMA,
                        format!("duplicate agent target `{}`", target.as_str()),
                    )
                    .at(file, "agent.targets"),
                );
            }
        }
        if !(MIN_AGENT_BUDGET..=MAX_AGENT_BUDGET).contains(&self.agent.budget) {
            issues.push(
                Issue::error(
                    codes::SCHEMA,
                    format!(
                        "budget must be between {MIN_AGENT_BUDGET} and {MAX_AGENT_BUDGET} lines (got {})",
                        self.agent.budget
                    ),
                )
                .at(file, "agent.budget"),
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

        for (id, over) in &self.overrides.commands {
            let base = format!("overrides.commands.{id}");
            if !is_valid_id(id) {
                issues.push(
                    Issue::error(
                        codes::SCHEMA,
                        format!("invalid command id `{id}` (kebab-case, max {MAX_ID_LEN} chars)"),
                    )
                    .at(file, base.clone()),
                );
            }
            if let Some(desc) = &over.desc {
                check_single_line(
                    &mut issues,
                    file,
                    &format!("{base}.desc"),
                    "desc",
                    desc,
                    MAX_DESC_LEN,
                );
            }
            if let Some(run) = &over.run {
                check_run(&mut issues, file, &format!("{base}.run"), "run", run);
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

    fn parse(text: &str) -> ProjectFile {
        yaml::parse(text, "mazo.yaml").expect("project must parse")
    }

    fn has_error_at(project: &ProjectFile, code: &str, path: &str) -> bool {
        project.validate("mazo.yaml").iter().any(|issue| {
            issue.severity == Severity::Error
                && issue.code == code
                && issue.path.as_deref() == Some(path)
        })
    }

    #[test]
    fn minimal_project_and_agent_defaults_are_valid() {
        let project = parse("version: 1\nstacks: [rust]\n");
        assert_eq!(project.validate("mazo.yaml"), Vec::new());
        assert_eq!(project.agent.budget, DEFAULT_AGENT_BUDGET);
        assert_eq!(project.agent.lang, Lang::En);
        assert_eq!(
            project.agent.targets,
            vec![
                AgentTarget::OpenCode,
                AgentTarget::Claude,
                AgentTarget::Codex
            ]
        );

        let partial = parse("version: 1\nstacks: [rust]\nagent:\n  budget: 80\n");
        assert_eq!(partial.validate("mazo.yaml"), Vec::new());
        assert_eq!(partial.agent.budget, 80);
        assert_eq!(partial.agent.targets.len(), 3);
    }

    #[test]
    fn validates_header_and_stacks() {
        assert!(has_error_at(
            &parse("version: 2\nstacks: [rust]\n"),
            codes::SCHEMA,
            "version"
        ));
        assert!(has_error_at(
            &parse("version: 1\nstacks: []\n"),
            codes::SCHEMA,
            "stacks"
        ));
        assert!(has_error_at(
            &parse("version: 1\nstacks: [Rust]\n"),
            codes::SCHEMA,
            "stacks[0]"
        ));
        assert!(has_error_at(
            &parse("version: 1\nstacks: [rust, rust]\n"),
            codes::DUPLICATE_STACK,
            "stacks[1]"
        ));
    }

    #[test]
    fn validates_vars_and_agent_config() {
        assert!(has_error_at(
            &parse("version: 1\nstacks: [rust]\nvars:\n  Bad: x\n"),
            codes::SCHEMA,
            "vars.Bad"
        ));
        assert!(has_error_at(
            &parse("version: 1\nstacks: [rust]\nagent:\n  targets: []\n"),
            codes::SCHEMA,
            "agent.targets"
        ));
        assert!(has_error_at(
            &parse("version: 1\nstacks: [rust]\nagent:\n  targets: [claude, claude]\n"),
            codes::SCHEMA,
            "agent.targets"
        ));
        assert!(has_error_at(
            &parse("version: 1\nstacks: [rust]\nagent:\n  budget: 19\n"),
            codes::SCHEMA,
            "agent.budget"
        ));
        assert!(has_error_at(
            &parse("version: 1\nstacks: [rust]\nagent:\n  budget: 501\n"),
            codes::SCHEMA,
            "agent.budget"
        ));
        assert_eq!(
            parse("version: 1\nstacks: [rust]\nagent:\n  budget: 20\n").validate("mazo.yaml"),
            Vec::new()
        );
        assert_eq!(
            parse("version: 1\nstacks: [rust]\nagent:\n  budget: 500\n").validate("mazo.yaml"),
            Vec::new()
        );
    }

    #[test]
    fn accepts_snake_case_vars_used_by_commands() {
        let project = parse(
            "version: 1\nstacks: [rust]\nvars:\n  api_crate: api\ncommands:\n  dev:\n    desc: Run the API.\n    run: cargo run -p {{vars.api_crate}}\n",
        );
        assert_eq!(project.validate("mazo.yaml"), Vec::new());
        assert_eq!(project.vars["api_crate"], "api");
    }

    #[test]
    fn validates_local_commands_and_overrides() {
        assert!(has_error_at(
            &parse(
                "version: 1\nstacks: [rust]\ncommands:\n  Bad:\n    desc: Desc.\n    run: echo hi\n"
            ),
            codes::SCHEMA,
            "commands.Bad"
        ));
        assert!(has_error_at(
            &parse(
                "version: 1\nstacks: [rust]\ncommands:\n  local:\n    desc: Desc.\n    run: \"\"\n"
            ),
            codes::SCHEMA,
            "commands.local.run"
        ));
        assert!(has_error_at(
            &parse(
                "version: 1\nstacks: [rust]\noverrides:\n  commands:\n    test:\n      run: \"\"\n"
            ),
            codes::SCHEMA,
            "overrides.commands.test.run"
        ));
        assert!(has_error_at(
            &parse(
                "version: 1\nstacks: [rust]\noverrides:\n  commands:\n    test:\n      desc: \"\"\n"
            ),
            codes::SCHEMA,
            "overrides.commands.test.desc"
        ));
        let empty_override =
            parse("version: 1\nstacks: [rust]\noverrides:\n  commands:\n    test: {}\n");
        assert_eq!(
            empty_override.validate("mazo.yaml"),
            Vec::new(),
            "empty override is a resolve error"
        );
    }

    #[test]
    fn unknown_fields_and_bad_enums_are_schema_errors() {
        for text in [
            "version: 1\nstacks: [rust]\nextra: true\n",
            "version: 1\nstacks: [rust]\nagent:\n  lang: es\n",
            "version: 1\nstacks: [rust]\nagent:\n  targets: [nope]\n",
            "version: 1\nstacks: [rust]\ncommands:\n  local:\n    desc: Desc.\n    run: echo hi\n    extra: 1\n",
        ] {
            let err = yaml::parse::<ProjectFile>(text, "mazo.yaml").unwrap_err();
            assert_eq!(err.code, codes::SCHEMA);
        }
    }
}
