//! `mazo show <pack>` renderers.

use indexmap::IndexMap;
use serde::Serialize;

use crate::registry::LoadedPack;
use crate::render::json_line;

/// Human summary of a pack (no doc bodies).
#[must_use]
pub fn render_human(pack: &LoadedPack) -> String {
    let manifest = &pack.manifest;
    let mut header = format!(
        "{} {} · {} · {}\n{}\n",
        manifest.id,
        pack.version,
        manifest.category.as_str(),
        manifest.title,
        manifest.description
    );
    if !manifest.tags.is_empty() {
        header.push_str(&format!("tags: {}\n", manifest.tags.join(", ")));
    }

    let mut sections: Vec<String> = Vec::new();

    if !manifest.tools.is_empty() {
        let name_width = manifest.tools.keys().map(String::len).max().unwrap_or(0);
        let requirements: Vec<String> = manifest
            .tools
            .values()
            .map(|spec| spec.version.clone().unwrap_or_else(|| "-".to_string()))
            .collect();
        let requirement_width = requirements.iter().map(String::len).max().unwrap_or(1);
        let mut section = format!("tools ({}):\n", manifest.tools.len());
        for ((name, spec), requirement) in manifest.tools.iter().zip(&requirements) {
            section.push_str(&format!(
                "  {name:<name_width$}  {requirement:<requirement_width$}  {}\n",
                spec.why
            ));
        }
        sections.push(section);
    }

    if !manifest.commands.is_empty() {
        let id_width = manifest.commands.keys().map(String::len).max().unwrap_or(0);
        let mut section = format!("commands ({}):\n", manifest.commands.len());
        for (id, spec) in &manifest.commands {
            section.push_str(&format!("  {id:<id_width$}  {}\n", spec.desc));
        }
        sections.push(section);
    }

    if !manifest.rules.is_empty() {
        let mut section = format!("rules ({}):\n", manifest.rules.len());
        for rule in &manifest.rules {
            section.push_str(&format!("  - {rule}\n"));
        }
        sections.push(section);
    }

    if !manifest.docs.is_empty() {
        let id_width = manifest
            .docs
            .iter()
            .map(|doc| doc.id.len())
            .max()
            .unwrap_or(0);
        let mut section = format!("docs ({}):\n", manifest.docs.len());
        for doc in &manifest.docs {
            section.push_str(&format!("  {:<id_width$}  {}\n", doc.id, doc.summary));
        }
        sections.push(section);
    }

    let mut out = header.trim_end_matches('\n').to_string();
    for section in sections {
        out.push_str("\n\n");
        out.push_str(section.trim_end_matches('\n'));
    }
    out.push('\n');
    out
}

#[derive(Serialize)]
struct ShowJson<'a> {
    id: &'a str,
    version: String,
    title: &'a str,
    category: &'a str,
    description: &'a str,
    tags: &'a [String],
    tools: Vec<ShowTool<'a>>,
    commands: Vec<ShowCommand<'a>>,
    rules: &'a [String],
    docs: Vec<ShowDoc<'a>>,
}

#[derive(Serialize)]
struct ShowTool<'a> {
    name: &'a str,
    bin: &'a str,
    version: Option<&'a str>,
    why: &'a str,
    install: &'a IndexMap<String, String>,
}

#[derive(Serialize)]
struct ShowCommand<'a> {
    id: &'a str,
    desc: &'a str,
    run: &'a str,
}

#[derive(Serialize)]
struct ShowDoc<'a> {
    id: &'a str,
    summary: &'a str,
}

/// Compact JSON summary (doc bodies are never included).
#[must_use]
pub fn render_json(pack: &LoadedPack) -> String {
    let manifest = &pack.manifest;
    let json = ShowJson {
        id: &manifest.id,
        version: pack.version.to_string(),
        title: &manifest.title,
        category: manifest.category.as_str(),
        description: &manifest.description,
        tags: &manifest.tags,
        tools: manifest
            .tools
            .iter()
            .map(|(name, spec)| ShowTool {
                name,
                bin: spec.bin.as_deref().unwrap_or(name),
                version: spec.version.as_deref(),
                why: &spec.why,
                install: &spec.install,
            })
            .collect(),
        commands: manifest
            .commands
            .iter()
            .map(|(id, spec)| ShowCommand {
                id,
                desc: &spec.desc,
                run: &spec.run,
            })
            .collect(),
        rules: &manifest.rules,
        docs: manifest
            .docs
            .iter()
            .map(|doc| ShowDoc {
                id: &doc.id,
                summary: &doc.summary,
            })
            .collect(),
    };
    json_line(&json)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::issue::Issue;
    use indexmap::IndexMap;
    use semver::Version;

    const MANIFEST: &str = r#"
id: demo
version: 1.2.3
title: Demo
category: tooling
description: Demo pack.
tags: [one, two]
tools:
  tool-x:
    bin: real-x
    version: ">=2"
    why: Do things.
    install:
      mise: mise use -g x@latest
  tool-y:
    why: Other things.
commands:
  build:
    desc: Build it.
    run: echo build
  test-long-name:
    desc: Test it.
    run: echo test
rules:
  - Keep it small.
docs:
  - id: guide
    summary: How to use it.
    body: |
      # Secret body
"#;

    fn loaded() -> LoadedPack {
        let manifest: crate::model::pack::PackManifest =
            crate::yaml::parse(MANIFEST, "test/pack.yaml").unwrap();
        let docs = IndexMap::from([("guide".to_string(), "# Secret body\n".to_string())]);
        let version = Version::parse(&manifest.version).unwrap();
        LoadedPack {
            manifest,
            version,
            docs,
            label: "test/demo".to_string(),
            warnings: Vec::<Issue>::new(),
        }
    }

    #[test]
    fn human_output_has_sections_and_alignment() {
        let pack = loaded();
        let rendered = render_human(&pack);
        let expected = "\
demo 1.2.3 · tooling · Demo
Demo pack.
tags: one, two

tools (2):
  tool-x  >=2  Do things.
  tool-y  -    Other things.

commands (2):
  build           Build it.
  test-long-name  Test it.

rules (1):
  - Keep it small.

docs (1):
  guide  How to use it.
";
        assert_eq!(rendered, expected);
    }

    #[test]
    fn human_output_omits_empty_sections() {
        let mut manifest: crate::model::pack::PackManifest = crate::yaml::parse(
            "id: mini\nversion: 1.0.0\ntitle: Mini\ncategory: cli\ndescription: Mini pack.\n",
            "test/pack.yaml",
        )
        .unwrap();
        let version = Version::parse(&manifest.version).unwrap();
        manifest.version = version.to_string();
        let pack = LoadedPack {
            manifest,
            version,
            docs: IndexMap::new(),
            label: "test/mini".into(),
            warnings: Vec::new(),
        };
        let rendered = render_human(&pack);
        assert_eq!(rendered, "mini 1.0.0 · cli · Mini\nMini pack.\n");
        assert!(!rendered.contains("tags:"));
    }

    #[test]
    fn json_never_includes_doc_bodies() {
        let pack = loaded();
        let rendered = render_json(&pack);
        assert!(!rendered.contains("Secret body"));
        let value: serde_json::Value = serde_json::from_str(&rendered).unwrap();
        assert_eq!(value["id"], "demo");
        assert_eq!(value["version"], "1.2.3");
        assert_eq!(value["tools"][0]["name"], "tool-x");
        assert_eq!(value["tools"][0]["bin"], "real-x");
        assert_eq!(value["tools"][0]["version"], ">=2");
        assert_eq!(value["tools"][1]["bin"], "tool-y");
        assert_eq!(value["tools"][1]["version"], serde_json::Value::Null);
        assert_eq!(value["tools"][0]["install"]["mise"], "mise use -g x@latest");
        assert_eq!(value["docs"][0]["summary"], "How to use it.");
    }
}
