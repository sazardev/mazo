//! `mazo brief` renderer: the token-minimal project context.

use crate::model::resolved::ResolvedStack;

/// Render the brief. Sections with no content are omitted; there are no
/// decorative blank lines and no `vars` section (values already appear where
/// they are used).
#[must_use]
pub fn render(resolved: &ResolvedStack) -> String {
    let mut lines: Vec<String> = Vec::new();

    let stack: Vec<&str> = resolved.packs.iter().map(|pack| pack.id.as_str()).collect();
    lines.push(format!("stack: {}", stack.join(", ")));

    if !resolved.tools.is_empty() {
        let tools: Vec<String> = resolved
            .tools
            .iter()
            .map(|tool| match &tool.version_raw {
                Some(requirement) => format!("{} ({requirement})", tool.name),
                None => tool.name.clone(),
            })
            .collect();
        lines.push(format!("tools: {}", tools.join(", ")));
    }

    if !resolved.commands.is_empty() {
        lines.push("commands:".to_string());
        let id_width = resolved
            .commands
            .iter()
            .map(|command| command.id.len())
            .max()
            .unwrap_or(0);
        for command in &resolved.commands {
            lines.push(format!(
                "  {:<id_width$}  {}  ->  {}",
                command.id, command.desc, command.run
            ));
        }
    }

    if !resolved.rules.is_empty() {
        lines.push("rules:".to_string());
        for rule in &resolved.rules {
            lines.push(format!("  - {rule}"));
        }
    }

    if !resolved.docs.is_empty() {
        lines.push("docs (mazo docs <pack>/<topic>):".to_string());
        let references: Vec<String> = resolved
            .docs
            .iter()
            .map(|doc| format!("{}/{}", doc.pack, doc.topic))
            .collect();
        let width = references.iter().map(String::len).max().unwrap_or(0);
        for (reference, doc) in references.iter().zip(&resolved.docs) {
            lines.push(format!("  {reference:<width$}  {}", doc.summary));
        }
    }

    let mut out = lines.join("\n");
    out.push('\n');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::pack::Category;
    use crate::model::resolved::{
        Origin, ResolvedCommand, ResolvedDoc, ResolvedPack, ResolvedTool,
    };
    use indexmap::IndexMap;
    use semver::Version;

    fn sample_stack() -> ResolvedStack {
        let version = Version::parse("1.0.0").unwrap();
        let mut vars = IndexMap::new();
        vars.insert("api".to_string(), "crate".to_string());
        ResolvedStack {
            packs: vec![
                ResolvedPack {
                    id: "rust".to_string(),
                    version: version.clone(),
                    title: "Rust".to_string(),
                    category: Category::Language,
                    description: "Rust tools.".to_string(),
                },
                ResolvedPack {
                    id: "postgres".to_string(),
                    version,
                    title: "PostgreSQL".to_string(),
                    category: Category::Database,
                    description: "Postgres tools.".to_string(),
                },
            ],
            vars,
            tools: vec![ResolvedTool {
                name: "cargo".to_string(),
                bin: "cargo".to_string(),
                version: None,
                version_raw: Some(">=1.85".to_string()),
                why: "Build.".to_string(),
                install: IndexMap::new(),
                packs: vec!["rust".to_string()],
            }],
            commands: vec![
                ResolvedCommand {
                    id: "build".to_string(),
                    desc: "Build everything.".to_string(),
                    run: "cargo build --workspace".to_string(),
                    origin: Origin::Pack("rust".to_string()),
                },
                ResolvedCommand {
                    id: "db".to_string(),
                    desc: "Open psql.".to_string(),
                    run: "psql \"$DATABASE_URL\"".to_string(),
                    origin: Origin::Pack("postgres".to_string()),
                },
            ],
            rules: vec!["Keep it small.".to_string()],
            docs: vec![
                ResolvedDoc {
                    pack: "rust".to_string(),
                    topic: "errors".to_string(),
                    summary: "Error conventions.".to_string(),
                    body: "# Errors\n".to_string(),
                },
                ResolvedDoc {
                    pack: "postgres".to_string(),
                    topic: "migrations".to_string(),
                    summary: "Migration workflow.".to_string(),
                    body: "# Migrations\n".to_string(),
                },
            ],
            warnings: Vec::new(),
        }
    }

    #[test]
    fn renders_expected_shape_and_is_deterministic() {
        let stack = sample_stack();
        let rendered = render(&stack);
        let expected = "\
stack: rust, postgres
tools: cargo (>=1.85)
commands:
  build  Build everything.  ->  cargo build --workspace
  db     Open psql.  ->  psql \"$DATABASE_URL\"
rules:
  - Keep it small.
docs (mazo docs <pack>/<topic>):
  rust/errors          Error conventions.
  postgres/migrations  Migration workflow.
";
        assert_eq!(rendered, expected);
        assert_eq!(render(&stack), render(&stack));
    }

    #[test]
    fn omits_empty_sections_and_never_prints_vars() {
        let mut stack = sample_stack();
        stack.tools.clear();
        stack.commands.clear();
        stack.rules.clear();
        stack.docs.clear();
        let rendered = render(&stack);
        assert_eq!(rendered, "stack: rust, postgres\n");
        assert!(!rendered.contains("vars"));
        assert!(!rendered.contains("crate"));
    }

    #[test]
    fn tool_without_requirement_has_no_parentheses() {
        let mut stack = sample_stack();
        stack.tools[0].version_raw = None;
        stack.commands.clear();
        stack.rules.clear();
        stack.docs.clear();
        let rendered = render(&stack);
        assert!(rendered.contains("tools: cargo\n"));
    }
}
