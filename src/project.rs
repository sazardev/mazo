//! Discovery and loading of `mazo.yaml`.

use std::path::{Component, Path, PathBuf};

use crate::issue::{Failure, Issue, codes};
use crate::model::project::ProjectFile;
use crate::yaml;

pub const PROJECT_FILE_NAME: &str = "mazo.yaml";

/// A loaded project together with where it came from.
#[derive(Debug, Clone)]
pub struct ProjectContext {
    /// Absolute (or cwd-joined) path to the project file.
    pub path: PathBuf,
    /// Directory that contains the project file (the recipe working dir).
    pub dir: PathBuf,
    /// Label used in diagnostics (never an absolute path unless the user
    /// passed one with `--file`).
    pub label: String,
    pub file: ProjectFile,
}

/// Find the project file: `--file` wins, otherwise search `cwd` and its
/// ancestors. Returns `(target_path, display_label)`.
pub fn resolve_project_path(
    explicit: Option<&Path>,
    cwd: &Path,
) -> Result<(PathBuf, String), Failure> {
    if let Some(path) = explicit {
        let target = if path.is_absolute() {
            path.to_path_buf()
        } else {
            cwd.join(path)
        };
        return Ok((target, path.to_string_lossy().into_owned()));
    }

    let mut current: Option<&Path> = Some(cwd);
    while let Some(dir) = current {
        let candidate = dir.join(PROJECT_FILE_NAME);
        if candidate.is_file() {
            let label = relative_path(cwd, &candidate);
            return Ok((candidate, label));
        }
        current = dir.parent();
    }

    Err(Failure::single(
        Issue::error(
            codes::PROJECT_NOT_FOUND,
            "no mazo.yaml found in the current directory or any parent directory",
        )
        .with_help("run 'mazo init --stacks <ids>' or pass --file <path>"),
    ))
}

/// Read, parse and schema-validate a project file at `target`.
pub fn load_project_at(target: &Path, label: &str) -> Result<ProjectFile, Failure> {
    let text = std::fs::read_to_string(target).map_err(|err| {
        Failure::single(
            Issue::error(codes::IO, format!("cannot read {label}: {err}")).with_file(label),
        )
    })?;
    let project: ProjectFile = yaml::parse(&text, label).map_err(Failure::single)?;
    let issues = project.validate(label);
    if issues.iter().any(Issue::is_error) {
        return Err(Failure::new(issues));
    }
    Ok(project)
}

/// Discover and load the project starting from `cwd`.
pub fn load_project(explicit: Option<&Path>, cwd: &Path) -> Result<ProjectContext, Failure> {
    let (path, label) = resolve_project_path(explicit, cwd)?;
    let file = load_project_at(&path, &label)?;
    let dir = path
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
    Ok(ProjectContext {
        path,
        dir,
        label,
        file,
    })
}

/// Path of `to` relative to `from_dir`, using `/` separators.
fn relative_path(from_dir: &Path, to: &Path) -> String {
    let from: Vec<Component<'_>> = from_dir.components().collect();
    let target: Vec<Component<'_>> = to.components().collect();
    let mut common = 0;
    while common < from.len() && common < target.len() && from[common] == target[common] {
        common += 1;
    }
    let mut parts: Vec<String> = Vec::new();
    for _ in common..from.len() {
        parts.push("..".to_string());
    }
    for component in &target[common..] {
        parts.push(component.as_os_str().to_string_lossy().into_owned());
    }
    if parts.is_empty() {
        ".".to_string()
    } else {
        parts.join("/")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_is_relative_to_cwd() {
        let cwd = Path::new("/work/app");
        assert_eq!(
            relative_path(cwd, Path::new("/work/app/mazo.yaml")),
            "mazo.yaml"
        );
        assert_eq!(
            relative_path(cwd, Path::new("/work/mazo.yaml")),
            "../mazo.yaml"
        );
        assert_eq!(
            relative_path(cwd, Path::new("/other/mazo.yaml")),
            "../../other/mazo.yaml"
        );
    }

    #[test]
    fn explicit_file_keeps_user_label() {
        let cwd = Path::new("/work/app");
        let (target, label) =
            resolve_project_path(Some(Path::new("../shared/mazo.yaml")), cwd).unwrap();
        assert_eq!(target, Path::new("/work/app/../shared/mazo.yaml"));
        assert_eq!(label, "../shared/mazo.yaml");
    }

    #[test]
    fn discovery_walks_up_and_reports_not_found() {
        let temp = tempfile::tempdir().unwrap();
        let nested = temp.path().join("a/b");
        std::fs::create_dir_all(&nested).unwrap();

        let failure = resolve_project_path(None, &nested).unwrap_err();
        assert_eq!(failure.issues[0].code, codes::PROJECT_NOT_FOUND);

        std::fs::write(
            temp.path().join("mazo.yaml"),
            "version: 1\nstacks: [rust]\n",
        )
        .unwrap();
        let (target, label) = resolve_project_path(None, &nested).unwrap();
        assert_eq!(target, temp.path().join("mazo.yaml"));
        assert_eq!(label, "../../mazo.yaml");

        let (target, label) = resolve_project_path(None, temp.path()).unwrap();
        assert_eq!(target, temp.path().join("mazo.yaml"));
        assert_eq!(label, "mazo.yaml");
    }

    #[test]
    fn load_project_reports_io_errors_and_schema_errors() {
        let temp = tempfile::tempdir().unwrap();
        let missing = temp.path().join("nope.yaml");
        let failure = load_project_at(&missing, "nope.yaml").unwrap_err();
        assert_eq!(failure.issues[0].code, codes::IO);
        assert_eq!(failure.issues[0].file.as_deref(), Some("nope.yaml"));

        let invalid = temp.path().join("mazo.yaml");
        std::fs::write(&invalid, "version: 1\nstacks: [rust]\nextra: true\n").unwrap();
        let failure = load_project(Some(Path::new("mazo.yaml")), temp.path()).unwrap_err();
        assert_eq!(failure.issues[0].code, codes::SCHEMA);
    }
}
