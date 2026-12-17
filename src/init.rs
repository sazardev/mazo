//! `mazo init`: create a starter `mazo.yaml`.

use std::path::Path;

use crate::issue::{Failure, Issue, codes};
use crate::model::ids::{MAX_ID_LEN, is_valid_id};
use crate::registry::Registry;
use crate::resolve::unknown_pack;

pub const DEFAULT_FILE_NAME: &str = "mazo.yaml";

/// Create `mazo.yaml` with the requested packs. Returns the status message to
/// print on stdout.
pub fn run_init(
    stacks: &str,
    explicit_file: Option<&Path>,
    force: bool,
    cwd: &Path,
    registry: &Registry,
) -> Result<String, Failure> {
    let ids = parse_stack_list(stacks, registry)?;

    let (target, label) = match explicit_file {
        Some(path) => {
            let target = if path.is_absolute() {
                path.to_path_buf()
            } else {
                cwd.join(path)
            };
            (target, path.to_string_lossy().into_owned())
        }
        None => (cwd.join(DEFAULT_FILE_NAME), DEFAULT_FILE_NAME.to_string()),
    };

    if target.exists() && !force {
        return Err(Failure::single(
            Issue::error(codes::IO, format!("{label}: file already exists"))
                .with_file(&label)
                .with_help("use --force to overwrite"),
        ));
    }

    let mut content = String::from("version: 1\nstacks:\n");
    for id in &ids {
        content.push_str(&format!("  - {id}\n"));
    }

    write_atomic(&target, &content).map_err(|err| {
        Failure::single(
            Issue::error(codes::IO, format!("cannot write {label}: {err}"))
                .with_file(label.clone()),
        )
    })?;

    let plural = if ids.len() == 1 { "" } else { "s" };
    Ok(format!(
        "created {label} ({} pack{plural}). Next: mazo validate && mazo brief",
        ids.len()
    ))
}

fn parse_stack_list(input: &str, registry: &Registry) -> Result<Vec<String>, Failure> {
    let parts: Vec<&str> = input.split(',').collect();
    if input.trim().is_empty() || parts.iter().any(|part| part.trim().is_empty()) {
        return Err(Failure::single(
            Issue::error(
                codes::SCHEMA,
                "invalid --stacks list: expected comma-separated pack ids",
            )
            .with_help("example: mazo init --stacks rust,postgres"),
        ));
    }

    let mut issues: Vec<Issue> = Vec::new();
    let mut ids: Vec<String> = Vec::new();
    for raw in parts {
        let id = raw.trim();
        if !is_valid_id(id) {
            issues.push(Issue::error(
                codes::SCHEMA,
                format!("invalid pack id `{id}` (kebab-case, max {MAX_ID_LEN} chars)"),
            ));
            continue;
        }
        if ids.iter().any(|existing| existing == id) {
            issues.push(Issue::error(
                codes::DUPLICATE_STACK,
                format!("pack `{id}` is listed more than once in --stacks"),
            ));
            continue;
        }
        if registry.get(id).is_none() {
            issues.push(unknown_pack(id, registry));
            continue;
        }
        ids.push(id.to_string());
    }

    if issues.is_empty() {
        Ok(ids)
    } else {
        Err(Failure::new(issues))
    }
}

fn write_atomic(target: &Path, content: &str) -> std::io::Result<()> {
    let parent = target
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let name = target.file_name().map_or_else(
        || DEFAULT_FILE_NAME.to_string(),
        |name| name.to_string_lossy().into_owned(),
    );
    let temp = parent.join(format!(".{name}.tmp-{}", std::process::id()));
    if let Err(err) = std::fs::write(&temp, content) {
        let _ = std::fs::remove_file(&temp);
        return Err(err);
    }
    if let Err(err) = std::fs::rename(&temp, target) {
        let _ = std::fs::remove_file(&temp);
        return Err(err);
    }
    Ok(())
}
