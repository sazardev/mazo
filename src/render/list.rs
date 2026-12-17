//! `mazo list` renderers.

use serde::Serialize;

use crate::model::pack::Category;
use crate::render::json_line;

/// One row of the pack catalog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListEntry {
    pub id: String,
    pub version: String,
    pub title: String,
    pub category: Category,
    pub description: String,
    pub tags: Vec<String>,
}

/// Human table, sorted by `id` (the caller provides the order).
#[must_use]
pub fn render_human(entries: &[ListEntry]) -> String {
    let id_width = entries
        .iter()
        .map(|entry| entry.id.len())
        .max()
        .unwrap_or(0)
        .max("id".len());
    let version_width = entries
        .iter()
        .map(|entry| entry.version.len())
        .max()
        .unwrap_or(0)
        .max("version".len());
    let category_width = entries
        .iter()
        .map(|entry| entry.category.as_str().len())
        .max()
        .unwrap_or(0)
        .max("category".len());

    let mut out = String::new();
    out.push_str(&format!(
        "{:<id_width$}  {:<version_width$}  {:<category_width$}  description\n",
        "id", "version", "category"
    ));
    for entry in entries {
        out.push_str(&format!(
            "{:<id_width$}  {:<version_width$}  {:<category_width$}  {}\n",
            entry.id,
            entry.version,
            entry.category.as_str(),
            entry.description
        ));
    }
    out
}

#[derive(Serialize)]
struct ListJson<'a> {
    packs: Vec<ListJsonPack<'a>>,
}

#[derive(Serialize)]
struct ListJsonPack<'a> {
    id: &'a str,
    version: &'a str,
    title: &'a str,
    category: &'a str,
    description: &'a str,
    tags: &'a [String],
}

/// Compact JSON: `{"packs":[...]}`.
#[must_use]
pub fn render_json(entries: &[ListEntry]) -> String {
    let json = ListJson {
        packs: entries
            .iter()
            .map(|entry| ListJsonPack {
                id: &entry.id,
                version: &entry.version,
                title: &entry.title,
                category: entry.category.as_str(),
                description: &entry.description,
                tags: &entry.tags,
            })
            .collect(),
    };
    json_line(&json)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: &str, version: &str, category: Category, description: &str) -> ListEntry {
        ListEntry {
            id: id.to_string(),
            version: version.to_string(),
            title: id.to_string(),
            category,
            description: description.to_string(),
            tags: vec!["tag".to_string()],
        }
    }

    #[test]
    fn aligns_columns_to_the_widest_cell() {
        let entries = vec![
            entry("rust", "1.0.0", Category::Language, "Rust tools."),
            entry("typescript", "1.0.0", Category::Database, "TS tools."),
        ];
        let rendered = render_human(&entries);
        assert_eq!(
            rendered,
            "id          version  category  description\n\
             rust        1.0.0    language  Rust tools.\n\
             typescript  1.0.0    database  TS tools.\n"
        );
    }

    #[test]
    fn json_has_compact_shape() {
        let entries = vec![entry("rust", "1.0.0", Category::Language, "Rust tools.")];
        let rendered = render_json(&entries);
        assert!(rendered.ends_with('\n'));
        assert_eq!(rendered.matches('\n').count(), 1);
        let value: serde_json::Value = serde_json::from_str(&rendered).unwrap();
        assert_eq!(value["packs"][0]["id"], "rust");
        assert_eq!(value["packs"][0]["category"], "language");
        assert_eq!(value["packs"][0]["tags"][0], "tag");
    }
}
