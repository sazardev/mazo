//! Mazo: stack context and tools for coding agents.

pub mod cli;
pub mod init;
pub mod issue;
pub mod model;
pub mod project;
pub mod registry;
pub mod render;
pub mod resolve;
pub mod yaml;

use std::path::Path;

use cli::{Cli, Command};
use issue::{Failure, Issue, codes};
use model::resolved::{ResolvedDoc, ResolvedStack};
use registry::{LoadedPack, Registry};
use render::list::ListEntry;
use render::validate as validate_render;

/// Result of executing one CLI invocation.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CmdOutput {
    pub stdout: String,
    pub stderr: String,
    pub code: u8,
}

impl CmdOutput {
    fn ok(stdout: String) -> Self {
        Self {
            stdout,
            stderr: String::new(),
            code: 0,
        }
    }
}

/// Execute a parsed CLI invocation from `cwd`.
///
/// This function does not print or exit; it returns what should be written to
/// stdout/stderr and the process exit code.
#[must_use]
pub fn execute(cli: &Cli, cwd: &Path) -> CmdOutput {
    match dispatch(cli, cwd) {
        Ok(output) => output,
        Err(failure) => CmdOutput {
            stdout: String::new(),
            stderr: validate_render::render_issues(&failure.issues),
            code: 1,
        },
    }
}

fn dispatch(cli: &Cli, cwd: &Path) -> Result<CmdOutput, Failure> {
    let file = cli.file.as_deref();
    match &cli.command {
        Command::Init { stacks, force } => {
            let registry = Registry::builtin()?;
            let message = init::run_init(stacks, file, *force, cwd, &registry)?;
            Ok(CmdOutput::ok(format!("{message}\n")))
        }
        Command::List { installed, json } => {
            let registry = Registry::builtin()?;
            let selected: Option<Vec<String>> = if *installed {
                Some(project::load_project(file, cwd)?.file.stacks)
            } else {
                None
            };
            let entries: Vec<ListEntry> = registry
                .iter_sorted()
                .filter(|pack| {
                    selected
                        .as_ref()
                        .is_none_or(|ids| ids.contains(&pack.manifest.id))
                })
                .map(list_entry)
                .collect();
            let stdout = if *json {
                render::list::render_json(&entries)
            } else {
                render::list::render_human(&entries)
            };
            Ok(CmdOutput::ok(stdout))
        }
        Command::Show { pack, json } => {
            let registry = Registry::builtin()?;
            let Some(loaded) = registry.get(pack) else {
                return Err(Failure::single(resolve::unknown_pack(pack, &registry)));
            };
            let stdout = if *json {
                render::show::render_json(loaded)
            } else {
                render::show::render_human(loaded)
            };
            Ok(CmdOutput::ok(stdout))
        }
        Command::Brief => {
            let registry = Registry::builtin()?;
            let context = project::load_project(file, cwd)?;
            let resolved = resolve::resolve(&context.file, &context.label, &registry)?;
            Ok(CmdOutput::ok(render::brief::render(&resolved)))
        }
        Command::Docs { reference } => {
            let registry = Registry::builtin()?;
            let context = project::load_project(file, cwd)?;
            let resolved = resolve::resolve(&context.file, &context.label, &registry)?;
            let stdout = match reference {
                None => render::docs::render_index(&resolved.docs),
                Some(reference) => resolve_docs_reference(&resolved, &registry, reference)?,
            };
            Ok(CmdOutput::ok(stdout))
        }
        Command::Validate { json } => Ok(run_validate(file, *json, cwd)),
    }
}

fn run_validate(file: Option<&Path>, json: bool, cwd: &Path) -> CmdOutput {
    let mut issues: Vec<Issue> = Vec::new();
    let mut pack_ids: Vec<String> = Vec::new();
    let mut label = file.map_or_else(
        || project::PROJECT_FILE_NAME.to_string(),
        |path| path.to_string_lossy().into_owned(),
    );
    let mut ok_line: Option<String> = None;

    match Registry::builtin() {
        Err(failure) => issues.extend(failure.issues),
        Ok(registry) => match project::resolve_project_path(file, cwd) {
            Err(failure) => issues.extend(failure.issues),
            Ok((target, resolved_label)) => {
                label = resolved_label;
                match project::load_project_at(&target, &label) {
                    Err(failure) => issues.extend(failure.issues),
                    Ok(project) => {
                        pack_ids.clone_from(&project.stacks);
                        match resolve::resolve(&project, &label, &registry) {
                            Ok(resolved) => {
                                issues.extend(resolved.warnings.iter().cloned());
                                if issues.is_empty() {
                                    ok_line = Some(validate_render::render_ok(&label, &resolved));
                                }
                            }
                            Err(failure) => issues.extend(failure.issues),
                        }
                    }
                }
            }
        },
    }

    if json {
        let (stdout, ok) = validate_render::render_json(&label, &pack_ids, &issues);
        return CmdOutput {
            stdout,
            stderr: String::new(),
            code: u8::from(!ok),
        };
    }

    if issues.is_empty() {
        return CmdOutput::ok(ok_line.unwrap_or_default());
    }

    let ok = !issues.iter().any(Issue::is_error);
    let mut stderr = validate_render::render_issues(&issues);
    stderr.push_str(&validate_render::render_summary(&issues, &label));
    CmdOutput {
        stdout: String::new(),
        stderr,
        code: u8::from(!ok),
    }
}

fn resolve_docs_reference(
    resolved: &ResolvedStack,
    registry: &Registry,
    reference: &str,
) -> Result<String, Failure> {
    if let Some((pack_id, topic)) = reference.split_once('/') {
        if !resolved.packs.iter().any(|pack| pack.id == pack_id) {
            let issue = if registry.get(pack_id).is_some() {
                Issue::error(
                    codes::UNKNOWN_PACK,
                    format!("pack `{pack_id}` is not selected in this project"),
                )
                .with_help(format!(
                    "selected packs: {}",
                    resolved
                        .packs
                        .iter()
                        .map(|pack| pack.id.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ))
            } else {
                resolve::unknown_pack(pack_id, registry)
            };
            return Err(Failure::single(issue));
        }

        if let Some(doc) = resolved
            .docs
            .iter()
            .find(|doc| doc.pack == pack_id && doc.topic == topic)
        {
            return Ok(render::docs::render_body(&doc.body));
        }

        let topics: Vec<String> = resolved
            .docs
            .iter()
            .filter(|doc| doc.pack == pack_id)
            .map(|doc| format!("{}/{}", doc.pack, doc.topic))
            .collect();
        let mut issue = Issue::error(
            codes::UNKNOWN_TOPIC,
            format!("topic `{topic}` not found in pack `{pack_id}`"),
        );
        if !topics.is_empty() {
            issue = issue.with_help(format!("available topics: {}", topics.join(", ")));
        }
        return Err(Failure::single(issue));
    }

    let matches: Vec<&ResolvedDoc> = resolved
        .docs
        .iter()
        .filter(|doc| doc.topic == reference)
        .collect();
    match matches.as_slice() {
        [] => {
            let available: Vec<String> = resolved
                .docs
                .iter()
                .map(|doc| format!("{}/{}", doc.pack, doc.topic))
                .collect();
            let mut issue = Issue::error(
                codes::UNKNOWN_TOPIC,
                format!("no documentation topic `{reference}` in the selected packs"),
            );
            if !available.is_empty() {
                issue = issue.with_help(format!("available topics: {}", available.join(", ")));
            }
            Err(Failure::single(issue))
        }
        [doc] => Ok(render::docs::render_body(&doc.body)),
        many => {
            let candidates: Vec<String> = many
                .iter()
                .map(|doc| format!("{}/{}", doc.pack, doc.topic))
                .collect();
            Err(Failure::single(
                Issue::error(
                    codes::AMBIGUOUS_TOPIC,
                    format!("topic `{reference}` matches more than one pack"),
                )
                .with_help(format!("use one of: {}", candidates.join(", "))),
            ))
        }
    }
}

fn list_entry(pack: &LoadedPack) -> ListEntry {
    ListEntry {
        id: pack.manifest.id.clone(),
        version: pack.version.to_string(),
        title: pack.manifest.title.clone(),
        category: pack.manifest.category,
        description: pack.manifest.description.clone(),
        tags: pack.manifest.tags.clone(),
    }
}
