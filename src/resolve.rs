//! Resolution of a project against the pack registry.
//!
//! The algorithm is deterministic and order-preserving: packs are visited in
//! `stacks` order, commands/docs/rules/tools keep their declaration order, and
//! every problem is collected instead of failing on the first one.

use std::collections::{HashMap, HashSet};

use indexmap::IndexMap;
use semver::VersionReq;

use crate::issue::{Failure, Issue, codes};
use crate::model::ids::is_valid_var_name;
use crate::model::pack::CommandSpec;
use crate::model::project::ProjectFile;
use crate::model::resolved::{
    Origin, ResolvedCommand, ResolvedDoc, ResolvedPack, ResolvedStack, ResolvedTool,
};
use crate::registry::{LoadedPack, Registry};

/// Failure modes of `{{vars.<name>}}` interpolation.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum InterpolateError {
    #[error("undefined variable `{0}`")]
    UnknownVar(String),
    #[error("malformed variable placeholder")]
    BadPlaceholder,
}

/// Issue for an unknown pack, with the sorted list of available packs as help.
#[must_use]
pub fn unknown_pack(id: &str, registry: &Registry) -> Issue {
    Issue::error(
        codes::UNKNOWN_PACK,
        format!("pack `{id}` is not one of the available packs"),
    )
    .with_help(format!(
        "available packs: {}",
        registry.ids_sorted().join(", ")
    ))
}

/// Resolve the project against the registry.
///
/// On success, non-fatal issues are returned in [`ResolvedStack::warnings`].
/// On failure, every collected issue (errors and warnings) is in the
/// [`Failure`].
pub fn resolve(
    project: &ProjectFile,
    project_label: &str,
    registry: &Registry,
) -> Result<ResolvedStack, Failure> {
    let mut issues: Vec<Issue> = Vec::new();
    let mut selected: Vec<&LoadedPack> = Vec::new();

    // 1. Selected packs, in `stacks` order.
    for (index, stack_id) in project.stacks.iter().enumerate() {
        match registry.get(stack_id) {
            Some(pack) => {
                selected.push(pack);
                issues.extend(pack.warnings.iter().cloned());
            }
            None => issues.push(
                unknown_pack(stack_id, registry).at(project_label, format!("stacks[{index}]")),
            ),
        }
    }

    // 2. Overrides that point nowhere or set nothing.
    let available_commands = pack_command_ids(&selected);
    for (id, over) in &project.overrides.commands {
        let path = format!("overrides.commands.{id}");
        if over.run.is_none() && over.desc.is_none() {
            issues.push(
                Issue::error(
                    codes::OVERRIDE_EMPTY,
                    format!("override for command `{id}` sets neither `run` nor `desc`"),
                )
                .at(project_label, &path)
                .with_help("set `run`, `desc`, or both"),
            );
            continue;
        }
        if find_pack_command(&selected, id).is_none() {
            let help = if available_commands.is_empty() {
                "no pack commands are available".to_string()
            } else {
                format!("available commands: {}", available_commands.join(", "))
            };
            issues.push(
                Issue::error(
                    codes::OVERRIDE_UNKNOWN,
                    format!("override target command `{id}` is not defined by any selected pack"),
                )
                .at(project_label, &path)
                .with_help(help),
            );
        }
    }

    // 3. Commands: packs in order, overrides applied in place, then locals.
    let mut commands: Vec<ResolvedCommand> = Vec::new();
    let mut command_index: HashMap<String, usize> = HashMap::new();
    let mut overridden_emitted: HashSet<&str> = HashSet::new();

    for pack in &selected {
        for (id, spec) in &pack.manifest.commands {
            if let Some(over) = project.overrides.commands.get(id) {
                if overridden_emitted.insert(id.as_str()) {
                    let (desc, run, origin) = if over.run.is_none() && over.desc.is_none() {
                        // Reported above; keep the base command so later steps
                        // can still interpolate it.
                        (
                            spec.desc.clone(),
                            spec.run.clone(),
                            Origin::Pack(pack.manifest.id.clone()),
                        )
                    } else {
                        (
                            over.desc.clone().unwrap_or_else(|| spec.desc.clone()),
                            over.run.clone().unwrap_or_else(|| spec.run.clone()),
                            Origin::Override,
                        )
                    };
                    push_command(
                        &mut commands,
                        &mut command_index,
                        ResolvedCommand {
                            id: id.clone(),
                            desc,
                            run,
                            origin,
                        },
                    );
                }
                continue;
            }

            if let Some(&existing) = command_index.get(id.as_str()) {
                let first_pack = match &commands[existing].origin {
                    Origin::Pack(first) => first.clone(),
                    Origin::Override => "override".to_string(),
                    Origin::Project => "project".to_string(),
                };
                issues.push(
                    Issue::error(
                        codes::COMMAND_CONFLICT,
                        format!(
                            "command `{id}` is defined by both pack `{first_pack}` and pack `{}`",
                            pack.manifest.id
                        ),
                    )
                    .at(project_label, format!("commands.{id}"))
                    .with_help(format!(
                        "add overrides.commands.{id} or rename one of the commands"
                    )),
                );
                continue;
            }

            push_command(
                &mut commands,
                &mut command_index,
                ResolvedCommand {
                    id: id.clone(),
                    desc: spec.desc.clone(),
                    run: spec.run.clone(),
                    origin: Origin::Pack(pack.manifest.id.clone()),
                },
            );
        }
    }

    for (id, spec) in &project.commands {
        let path = format!("commands.{id}");
        if command_index.contains_key(id.as_str()) {
            issues.push(
                Issue::error(
                    codes::COMMAND_COLLISION,
                    format!("project command `{id}` collides with an existing pack command"),
                )
                .at(project_label, &path)
                .with_help(format!(
                    "use overrides.commands.{id} to replace a pack command or rename the local command"
                )),
            );
            continue;
        }
        push_command(
            &mut commands,
            &mut command_index,
            ResolvedCommand {
                id: id.clone(),
                desc: spec.desc.clone(),
                run: spec.run.clone(),
                origin: Origin::Project,
            },
        );
    }

    // 4. Variable interpolation over every final recipe.
    let mut used_vars: HashSet<String> = HashSet::new();
    for command in &mut commands {
        match interpolate_with_used(&command.run, &project.vars) {
            Ok((rendered, used)) => {
                command.run = rendered;
                used_vars.extend(used);
            }
            Err(InterpolateError::UnknownVar(name)) => {
                issues.push(
                    Issue::error(
                        codes::UNKNOWN_VAR,
                        format!(
                            "command `{}` references undefined variable `{name}`",
                            command.id
                        ),
                    )
                    .at(project_label, format!("vars.{name}"))
                    .with_help(format!("define vars.{name} in mazo.yaml")),
                );
            }
            Err(InterpolateError::BadPlaceholder) => {
                issues.push(
                    Issue::error(
                        codes::BAD_PLACEHOLDER,
                        format!(
                            "command `{}` has a malformed placeholder (expected {{{{vars.<name>}}}})",
                            command.id
                        ),
                    )
                    .at(project_label, interpolation_path(&command.origin, &command.id)),
                );
            }
        }
    }

    for name in project.vars.keys() {
        if !used_vars.contains(name) {
            issues.push(
                Issue::warning(
                    codes::UNUSED_VAR,
                    format!("variable `{name}` is defined but never used"),
                )
                .at(project_label, format!("vars.{name}"))
                .with_help(format!("remove it or reference it as {{{{vars.{name}}}}}")),
            );
        }
    }

    // 5. Docs.
    let mut docs: Vec<ResolvedDoc> = Vec::new();
    for pack in &selected {
        for doc in &pack.manifest.docs {
            if let Some(body) = pack.doc_body(&doc.id) {
                docs.push(ResolvedDoc {
                    pack: pack.manifest.id.clone(),
                    topic: doc.id.clone(),
                    summary: doc.summary.clone(),
                    body: body.to_string(),
                });
            }
        }
    }

    // 6. Rules (trimmed, deduplicated, order preserved).
    let mut rules: Vec<String> = Vec::new();
    let mut seen_rules: HashSet<String> = HashSet::new();
    for pack in &selected {
        for rule in &pack.manifest.rules {
            let trimmed = rule.trim().to_string();
            if !trimmed.is_empty() && seen_rules.insert(trimmed.clone()) {
                rules.push(trimmed);
            }
        }
    }

    // 7. Tools (first definition wins; identical redeclarations are merged).
    let mut tools: Vec<ResolvedTool> = Vec::new();
    let mut tool_index: HashMap<String, usize> = HashMap::new();
    for pack in &selected {
        for (name, spec) in &pack.manifest.tools {
            if let Some(&index) = tool_index.get(name.as_str()) {
                let existing = &tools[index];
                let bin = spec.bin.as_deref().unwrap_or(name.as_str());
                let same = existing.bin == bin
                    && existing.version_raw == spec.version
                    && existing.why == spec.why
                    && existing.install == spec.install;
                if same {
                    let existing = &mut tools[index];
                    if !existing.packs.contains(&pack.manifest.id) {
                        existing.packs.push(pack.manifest.id.clone());
                    }
                } else {
                    let first = tools[index].packs.first().cloned().unwrap_or_default();
                    issues.push(Issue::warning(
                        codes::TOOL_REDECLARED,
                        format!(
                            "tool `{name}` is redeclared with a different definition in pack `{}` (keeping the first definition from pack `{first}`)",
                            pack.manifest.id
                        ),
                    ));
                }
            } else {
                let version = spec
                    .version
                    .as_deref()
                    .and_then(|raw| VersionReq::parse(raw).ok());
                tools.push(ResolvedTool {
                    name: name.clone(),
                    bin: spec.bin.clone().unwrap_or_else(|| name.clone()),
                    version,
                    version_raw: spec.version.clone(),
                    why: spec.why.clone(),
                    install: spec.install.clone(),
                    packs: vec![pack.manifest.id.clone()],
                });
                tool_index.insert(name.clone(), tools.len() - 1);
            }
        }
    }

    if issues.iter().any(Issue::is_error) {
        return Err(Failure::new(issues));
    }

    let packs: Vec<ResolvedPack> = selected
        .iter()
        .map(|pack| ResolvedPack {
            id: pack.manifest.id.clone(),
            version: pack.version.clone(),
            title: pack.manifest.title.clone(),
            category: pack.manifest.category,
            description: pack.manifest.description.clone(),
        })
        .collect();

    Ok(ResolvedStack {
        packs,
        vars: project.vars.clone(),
        tools,
        commands,
        rules,
        docs,
        warnings: issues,
    })
}

/// Replace every `{{vars.<name>}}` placeholder with its value.
pub fn interpolate(
    input: &str,
    vars: &IndexMap<String, String>,
) -> Result<String, InterpolateError> {
    interpolate_with_used(input, vars).map(|(rendered, _)| rendered)
}

fn interpolate_with_used(
    input: &str,
    vars: &IndexMap<String, String>,
) -> Result<(String, Vec<String>), InterpolateError> {
    let mut output = String::with_capacity(input.len());
    let mut used: Vec<String> = Vec::new();
    let mut rest = input;
    loop {
        let Some(start) = rest.find("{{") else {
            output.push_str(rest);
            break;
        };
        output.push_str(&rest[..start]);
        let after_open = &rest[start + 2..];
        let Some(end) = after_open.find("}}") else {
            return Err(InterpolateError::BadPlaceholder);
        };
        let inner = after_open[..end].trim();
        let Some(name) = inner.strip_prefix("vars.") else {
            return Err(InterpolateError::BadPlaceholder);
        };
        if !is_valid_var_name(name) {
            return Err(InterpolateError::BadPlaceholder);
        }
        let Some(value) = vars.get(name) else {
            return Err(InterpolateError::UnknownVar(name.to_string()));
        };
        output.push_str(value);
        if !used.iter().any(|seen| seen == name) {
            used.push(name.to_string());
        }
        rest = &after_open[end + 2..];
    }
    Ok((output, used))
}

fn push_command(
    commands: &mut Vec<ResolvedCommand>,
    index: &mut HashMap<String, usize>,
    command: ResolvedCommand,
) {
    index.insert(command.id.clone(), commands.len());
    commands.push(command);
}

fn find_pack_command<'a>(
    selected: &[&'a LoadedPack],
    id: &str,
) -> Option<(&'a str, &'a CommandSpec)> {
    for pack in selected {
        if let Some(spec) = pack.manifest.commands.get(id) {
            return Some((pack.manifest.id.as_str(), spec));
        }
    }
    None
}

fn pack_command_ids(selected: &[&LoadedPack]) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    for pack in selected {
        for id in pack.manifest.commands.keys() {
            if !ids.contains(id) {
                ids.push(id.clone());
            }
        }
    }
    ids
}

fn interpolation_path(origin: &Origin, id: &str) -> String {
    match origin {
        Origin::Override => format!("overrides.commands.{id}"),
        Origin::Pack(_) | Origin::Project => format!("commands.{id}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::issue::Severity;
    use crate::model::pack::Category;
    use crate::model::project::ProjectFile;
    use crate::registry::test_support::registry;
    use crate::yaml;

    const ALPHA: &str = r#"
id: alpha
version: 1.0.0
title: Alpha
category: language
description: Alpha pack.
tools:
  cargo:
    version: ">=1.85"
    why: Build things.
commands:
  build:
    desc: Build alpha.
    run: "echo build {{vars.who}}"
  test:
    desc: Run alpha tests.
    run: echo alpha-test
rules:
  - Rule one.
  - Rule one.
  - "  Rule two.  "
docs:
  - id: guide
    summary: Alpha guide.
    body: |
      # Alpha guide
  - id: shared
    summary: Alpha testing topic.
    body: |
      # Alpha testing
"#;

    const BETA: &str = r#"
id: beta
version: 2.1.0
title: Beta
category: database
description: Beta pack.
tools:
  cargo:
    version: ">=1.85"
    why: Build things.
  psql:
    why: Query the database.
commands:
  test:
    desc: Run beta tests.
    run: echo beta-test
  query:
    desc: Run a query.
    run: echo query
rules:
  - Rule two.
  - Rule three.
docs:
  - id: shared
    summary: Beta testing topic.
    body: |
      # Beta testing
  - id: extra
    summary: Extra topic.
    file: docs/extra.md
"#;

    fn make_project(yaml_text: &str) -> ProjectFile {
        let project: ProjectFile = yaml::parse(yaml_text, "mazo.yaml").expect("project yaml");
        let issues = project.validate("mazo.yaml");
        assert!(
            !issues.iter().any(Issue::is_error),
            "invalid test project: {issues:?}"
        );
        project
    }

    fn errors(failure: &Failure) -> Vec<&Issue> {
        failure.issues.iter().filter(|i| i.is_error()).collect()
    }

    fn codes_of(failure: &Failure) -> Vec<&'static str> {
        errors(failure).iter().map(|i| i.code).collect()
    }

    fn code_of_one(failure: &Failure) -> &'static str {
        let errors = errors(failure);
        assert_eq!(errors.len(), 1, "expected one error, got {errors:?}");
        errors[0].code
    }

    #[test]
    fn resolves_in_declaration_order_and_applies_overrides() {
        let registry = registry(&[ALPHA, BETA]);
        let project = make_project(
            r#"
version: 1
stacks: [alpha, beta]
vars:
  who: world
commands:
  local:
    desc: Local command.
    run: "echo local {{vars.who}}"
overrides:
  commands:
    test:
      run: echo overridden
"#,
        );
        let resolved = resolve(&project, "mazo.yaml", &registry).expect("resolves");

        let pack_ids: Vec<&str> = resolved.packs.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(pack_ids, vec!["alpha", "beta"]);
        assert_eq!(resolved.packs[1].version.to_string(), "2.1.0");
        assert_eq!(resolved.packs[1].category, Category::Database);

        let commands: Vec<(&str, &str, &str, &Origin)> = resolved
            .commands
            .iter()
            .map(|c| (c.id.as_str(), c.desc.as_str(), c.run.as_str(), &c.origin))
            .collect();
        assert_eq!(
            commands,
            vec![
                (
                    "build",
                    "Build alpha.",
                    "echo build world",
                    &Origin::Pack("alpha".to_string()),
                ),
                (
                    "test",
                    "Run alpha tests.",
                    "echo overridden",
                    &Origin::Override,
                ),
                (
                    "query",
                    "Run a query.",
                    "echo query",
                    &Origin::Pack("beta".to_string()),
                ),
                (
                    "local",
                    "Local command.",
                    "echo local world",
                    &Origin::Project,
                ),
            ]
        );

        assert_eq!(
            resolved.rules,
            vec!["Rule one.", "Rule two.", "Rule three."]
        );

        let docs: Vec<String> = resolved
            .docs
            .iter()
            .map(|d| format!("{}/{}", d.pack, d.topic))
            .collect();
        assert_eq!(
            docs,
            vec!["alpha/guide", "alpha/shared", "beta/shared", "beta/extra"]
        );
        assert_eq!(resolved.docs[2].body, "# Beta testing\n");
        assert_eq!(resolved.docs[3].body, "# extra\n");

        let tools: Vec<(&str, &str, Option<&str>, Vec<&str>)> = resolved
            .tools
            .iter()
            .map(|t| {
                (
                    t.name.as_str(),
                    t.bin.as_str(),
                    t.version_raw.as_deref(),
                    t.packs.iter().map(String::as_str).collect(),
                )
            })
            .collect();
        assert_eq!(
            tools,
            vec![
                ("cargo", "cargo", Some(">=1.85"), vec!["alpha", "beta"]),
                ("psql", "psql", None, vec!["beta"]),
            ]
        );
        assert!(resolved.warnings.is_empty(), "{:?}", resolved.warnings);
    }

    #[test]
    fn override_with_desc_only_keeps_pack_run() {
        let registry = registry(&[ALPHA]);
        let project = make_project(
            r"
version: 1
stacks: [alpha]
vars:
  who: world
overrides:
  commands:
    test:
      desc: Custom description.
",
        );
        let resolved = resolve(&project, "mazo.yaml", &registry).expect("resolves");
        let test = resolved
            .commands
            .iter()
            .find(|c| c.id == "test")
            .expect("test command");
        assert_eq!(test.desc, "Custom description.");
        assert_eq!(test.run, "echo alpha-test");
        assert_eq!(test.origin, Origin::Override);
    }

    #[test]
    fn unknown_pack_lists_available_packs() {
        let registry = registry(&[ALPHA, BETA]);
        let project = make_project("version: 1\nstacks: [alpha, nope]\n");
        let failure = resolve(&project, "mazo.yaml", &registry).unwrap_err();
        let issue = errors(&failure)[0];
        assert_eq!(issue.code, codes::UNKNOWN_PACK);
        assert_eq!(issue.path.as_deref(), Some("stacks[1]"));
        assert!(issue.message.contains("`nope`"));
        assert_eq!(issue.help.as_deref(), Some("available packs: alpha, beta"));
    }

    #[test]
    fn command_conflict_names_both_packs_and_override_resolves_it() {
        let registry = registry(&[ALPHA, BETA]);
        let project = make_project("version: 1\nstacks: [alpha, beta]\nvars: {who: x}\n");
        let failure = resolve(&project, "mazo.yaml", &registry).unwrap_err();
        assert_eq!(code_of_one(&failure), codes::COMMAND_CONFLICT);
        let issue = errors(&failure)[0];
        assert_eq!(issue.path.as_deref(), Some("commands.test"));
        assert!(issue.message.contains("`alpha`"));
        assert!(issue.message.contains("`beta`"));
        assert_eq!(
            issue.help.as_deref(),
            Some("add overrides.commands.test or rename one of the commands")
        );

        let project = make_project(
            r"
version: 1
stacks: [alpha, beta]
vars: {who: x}
overrides:
  commands:
    test:
      desc: Shared test command.
      run: echo tests
",
        );
        let resolved = resolve(&project, "mazo.yaml", &registry).expect("override resolves");
        let tests: Vec<&ResolvedCommand> = resolved
            .commands
            .iter()
            .filter(|c| c.id == "test")
            .collect();
        assert_eq!(tests.len(), 1);
        assert_eq!(tests[0].desc, "Shared test command.");
        assert_eq!(tests[0].run, "echo tests");
        assert_eq!(tests[0].origin, Origin::Override);
    }

    #[test]
    fn override_unknown_and_empty_are_reported() {
        let registry = registry(&[ALPHA]);
        let project = make_project(
            r"
version: 1
stacks: [alpha]
vars: {who: x}
overrides:
  commands:
    nope:
      run: echo nope
    build: {}
",
        );
        let failure = resolve(&project, "mazo.yaml", &registry).unwrap_err();
        let mut codes_found = codes_of(&failure);
        codes_found.sort_unstable();
        assert_eq!(
            codes_found,
            vec![codes::OVERRIDE_EMPTY, codes::OVERRIDE_UNKNOWN]
        );
        let empty = errors(&failure)
            .into_iter()
            .find(|i| i.code == codes::OVERRIDE_EMPTY)
            .expect("override-empty issue");
        assert_eq!(empty.path.as_deref(), Some("overrides.commands.build"));
        let unknown = errors(&failure)
            .into_iter()
            .find(|i| i.code == codes::OVERRIDE_UNKNOWN)
            .expect("override-unknown issue");
        assert_eq!(
            unknown.help.as_deref(),
            Some("available commands: build, test")
        );
    }

    #[test]
    fn local_command_collision_with_pack_command() {
        let registry = registry(&[ALPHA]);
        let project = make_project(
            r"
version: 1
stacks: [alpha]
vars: {who: x}
commands:
  test:
    desc: Local test.
    run: echo local
",
        );
        let failure = resolve(&project, "mazo.yaml", &registry).unwrap_err();
        assert_eq!(code_of_one(&failure), codes::COMMAND_COLLISION);
        assert_eq!(errors(&failure)[0].path.as_deref(), Some("commands.test"));
    }

    #[test]
    fn local_command_same_id_as_override_is_a_collision() {
        let registry = registry(&[ALPHA]);
        let project = make_project(
            r"
version: 1
stacks: [alpha]
vars: {who: x}
commands:
  test:
    desc: Local test.
    run: echo local
overrides:
  commands:
    test:
      run: echo override
",
        );
        let failure = resolve(&project, "mazo.yaml", &registry).unwrap_err();
        assert_eq!(code_of_one(&failure), codes::COMMAND_COLLISION);
    }

    #[test]
    fn unknown_var_and_unused_var() {
        let registry = registry(&[ALPHA]);
        let project = make_project(
            r"
version: 1
stacks: [alpha]
vars:
  who: x
  spare: y
",
        );
        let resolved = resolve(&project, "mazo.yaml", &registry).expect("resolves");
        assert_eq!(resolved.warnings.len(), 1);
        assert_eq!(resolved.warnings[0].code, codes::UNUSED_VAR);
        assert_eq!(resolved.warnings[0].severity, Severity::Warning);
        assert_eq!(resolved.warnings[0].path.as_deref(), Some("vars.spare"));
        assert_eq!(
            resolved.warnings[0].help.as_deref(),
            Some("remove it or reference it as {{vars.spare}}")
        );

        let project = make_project(
            r"
version: 1
stacks: [alpha]
vars:
  other: x
",
        );
        let failure = resolve(&project, "mazo.yaml", &registry).unwrap_err();
        let issue = errors(&failure)[0];
        assert_eq!(issue.code, codes::UNKNOWN_VAR);
        assert_eq!(issue.path.as_deref(), Some("vars.who"));
        assert_eq!(issue.help.as_deref(), Some("define vars.who in mazo.yaml"));
        assert!(issue.message.contains("`build`"));
    }

    #[test]
    fn bad_placeholder_is_reported() {
        let registry = registry(&[ALPHA]);
        let project = make_project(
            r#"
version: 1
stacks: [alpha]
vars: {who: x}
commands:
  broken:
    desc: Broken template.
    run: "echo {{oops}}"
"#,
        );
        let failure = resolve(&project, "mazo.yaml", &registry).unwrap_err();
        let issues = errors(&failure);
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].code, codes::BAD_PLACEHOLDER);
        assert_eq!(issues[0].path.as_deref(), Some("commands.broken"));
    }

    #[test]
    fn tool_redeclared_warning_keeps_first_definition() {
        let other = r#"
id: gamma
version: 1.0.0
title: Gamma
category: tooling
description: Gamma pack.
tools:
  cargo:
    version: ">=1.90"
    why: Different reason.
commands:
  gamma:
    desc: Gamma command.
    run: echo gamma
"#;
        let registry = registry(&[ALPHA, other]);
        let project = make_project("version: 1\nstacks: [alpha, gamma]\nvars: {who: x}\n");
        let resolved = resolve(&project, "mazo.yaml", &registry).expect("resolves");
        let warnings: Vec<&Issue> = resolved.warnings.iter().collect();
        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0].code, codes::TOOL_REDECLARED);
        assert!(warnings[0].message.contains("`gamma`"));
        assert_eq!(resolved.tools.len(), 1);
        assert_eq!(resolved.tools[0].version_raw.as_deref(), Some(">=1.85"));
        assert_eq!(resolved.tools[0].packs, vec!["alpha"]);
    }

    #[test]
    fn interpolate_handles_vars_edge_cases() {
        let mut vars = IndexMap::new();
        vars.insert("x".to_string(), "value".to_string());
        vars.insert("y".to_string(), "{{vars.x}}".to_string());
        vars.insert("money".to_string(), "$HOME 'quoted'".to_string());

        vars.insert("api_crate".to_string(), "api".to_string());
        assert_eq!(interpolate("plain", &vars).unwrap(), "plain");
        assert_eq!(interpolate("{{vars.api_crate}}", &vars).unwrap(), "api");
        assert_eq!(interpolate("a {{vars.x}} b", &vars).unwrap(), "a value b");
        assert_eq!(interpolate("a {{ vars.x }} b", &vars).unwrap(), "a value b");
        assert_eq!(
            interpolate("{{vars.x}}/{{vars.x}}", &vars).unwrap(),
            "value/value"
        );
        assert_eq!(
            interpolate("{{vars.money}}", &vars).unwrap(),
            "$HOME 'quoted'"
        );
        assert_eq!(interpolate("{{vars.y}}", &vars).unwrap(), "{{vars.x}}");
        assert_eq!(
            interpolate("literal }} and {{vars.x}}", &vars).unwrap(),
            "literal }} and value"
        );

        assert_eq!(
            interpolate("{{vars.missing}}", &vars),
            Err(InterpolateError::UnknownVar("missing".to_string()))
        );
        for bad in ["{{x}}", "{{vars.}}", "{{vars.x", "{{ vars.x y }}", "{{"] {
            assert_eq!(
                interpolate(bad, &vars),
                Err(InterpolateError::BadPlaceholder),
                "{bad:?}"
            );
        }
    }

    #[test]
    fn pack_warnings_are_propagated() {
        let mut alpha = crate::registry::test_support::pack(ALPHA);
        alpha
            .warnings
            .push(Issue::warning(codes::DOC_LARGE, "doc `guide` is large"));
        let registry = crate::registry::test_support::registry_from(vec![alpha]);
        let project = make_project("version: 1\nstacks: [alpha]\nvars: {who: x}\n");
        let resolved = resolve(&project, "mazo.yaml", &registry).expect("resolves");
        assert_eq!(resolved.warnings.len(), 1);
        assert_eq!(resolved.warnings[0].code, codes::DOC_LARGE);
    }
}
