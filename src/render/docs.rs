//! `mazo docs` index renderer and topic body normalization.

use crate::model::resolved::ResolvedDoc;

/// Topic index: `pack/topic` padded plus the one-line summary.
/// Returns an empty string when there are no topics.
#[must_use]
pub fn render_index(docs: &[ResolvedDoc]) -> String {
    if docs.is_empty() {
        return String::new();
    }
    let references: Vec<String> = docs
        .iter()
        .map(|doc| format!("{}/{}", doc.pack, doc.topic))
        .collect();
    let width = references.iter().map(String::len).max().unwrap_or(0);
    let mut out = String::new();
    for (reference, doc) in references.iter().zip(docs) {
        out.push_str(&format!("{reference:<width$}  {}\n", doc.summary));
    }
    out
}

/// Normalize a documentation body for printing: trim trailing whitespace and
/// finish with exactly one newline.
#[must_use]
pub fn render_body(body: &str) -> String {
    let mut out = body.trim_end().to_string();
    out.push('\n');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(pack: &str, topic: &str, summary: &str, body: &str) -> ResolvedDoc {
        ResolvedDoc {
            pack: pack.to_string(),
            topic: topic.to_string(),
            summary: summary.to_string(),
            body: body.to_string(),
        }
    }

    #[test]
    fn index_aligns_references() {
        let docs = vec![
            doc("rust", "errors", "Error rules.", ""),
            doc("postgres", "migrations", "Migration rules.", ""),
        ];
        let rendered = render_index(&docs);
        assert_eq!(
            rendered,
            "rust/errors          Error rules.\npostgres/migrations  Migration rules.\n"
        );
    }

    #[test]
    fn index_is_empty_without_docs() {
        assert_eq!(render_index(&[]), "");
    }

    #[test]
    fn body_is_trimmed_and_newline_terminated() {
        assert_eq!(render_body("# Title\n\nText\n\n\n"), "# Title\n\nText\n");
        assert_eq!(render_body("no newline"), "no newline\n");
    }
}
