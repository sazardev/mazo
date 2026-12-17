//! Pack registry. In F0 it serves the packs embedded in the binary.

use include_dir::{Dir, include_dir};
use indexmap::IndexMap;
use semver::Version;

use crate::issue::{Failure, Issue, codes};
use crate::model::pack::{DOC_LARGE_BYTES, PackManifest};
use crate::yaml;

static PACKS: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/packs");

/// A pack manifest together with its loaded documentation.
#[derive(Debug, Clone)]
pub struct LoadedPack {
    pub manifest: PackManifest,
    pub version: Version,
    /// Documentation bodies keyed by topic id, in manifest order.
    pub docs: IndexMap<String, String>,
    /// Label used in diagnostics, for example `builtin/rust`.
    pub label: String,
    /// Non-fatal issues found while loading this pack.
    pub warnings: Vec<Issue>,
}

impl LoadedPack {
    /// Documentation body for `topic`, if present.
    #[must_use]
    pub fn doc_body(&self, topic: &str) -> Option<&str> {
        self.docs.get(topic).map(String::as_str)
    }
}

/// Set of available packs keyed by id.
#[derive(Debug, Clone, Default)]
pub struct Registry {
    packs: IndexMap<String, LoadedPack>,
}

impl Registry {
    /// Load and validate the packs embedded in the binary.
    pub fn builtin() -> Result<Self, Failure> {
        let mut dirs: Vec<&Dir<'_>> = PACKS.dirs().collect();
        dirs.sort_by(|a, b| a.path().cmp(b.path()));

        let mut issues = Vec::new();
        let mut packs = IndexMap::new();

        for dir in dirs {
            let Some(name) = dir.path().file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            let label = format!("builtin/{name}");
            let manifest_label = format!("{label}/pack.yaml");

            let Some(file) = dir.get_file(format!("{name}/pack.yaml")) else {
                issues.push(Issue::error(
                    codes::SCHEMA,
                    format!("missing pack.yaml for builtin pack `{name}`"),
                ));
                continue;
            };
            let Some(text) = file.contents_utf8() else {
                issues.push(
                    Issue::error(codes::YAML_SYNTAX, "pack.yaml is not valid UTF-8")
                        .with_file(manifest_label),
                );
                continue;
            };

            let manifest: PackManifest = match yaml::parse(text, &manifest_label) {
                Ok(manifest) => manifest,
                Err(issue) => {
                    issues.push(issue);
                    continue;
                }
            };

            let mut pack_issues = manifest.validate(&manifest_label);
            if manifest.id != name {
                pack_issues.push(
                    Issue::error(
                        codes::SCHEMA,
                        format!(
                            "pack id `{}` does not match directory `{name}`",
                            manifest.id
                        ),
                    )
                    .at(&manifest_label, "id"),
                );
            }

            let mut docs: IndexMap<String, String> = IndexMap::new();
            let mut warnings = Vec::new();
            if !pack_issues.iter().any(Issue::is_error) {
                for doc in &manifest.docs {
                    let doc_path = format!("docs.{}", doc.id);
                    let body = if let Some(rel) = &doc.file {
                        let Some(doc_file) = dir.get_file(format!("{name}/{rel}")) else {
                            pack_issues.push(
                                Issue::error(
                                    codes::DOC_IO,
                                    format!(
                                        "documentation file `{rel}` not found in pack `{name}`"
                                    ),
                                )
                                .at(&manifest_label, format!("{doc_path}.file")),
                            );
                            continue;
                        };
                        let Some(text) = doc_file.contents_utf8() else {
                            pack_issues.push(
                                Issue::error(
                                    codes::DOC_IO,
                                    format!("documentation file `{rel}` is not valid UTF-8"),
                                )
                                .at(&manifest_label, format!("{doc_path}.file")),
                            );
                            continue;
                        };
                        if text.trim().is_empty() {
                            pack_issues.push(
                                Issue::error(
                                    codes::DOC_IO,
                                    format!("documentation file `{rel}` is empty"),
                                )
                                .at(&manifest_label, format!("{doc_path}.file")),
                            );
                            continue;
                        }
                        text.to_string()
                    } else if let Some(body) = &doc.body {
                        body.clone()
                    } else {
                        continue;
                    };

                    if body.len() > DOC_LARGE_BYTES {
                        warnings.push(
                            Issue::warning(
                                codes::DOC_LARGE,
                                format!(
                                    "doc `{}` is {} bytes (soft limit {DOC_LARGE_BYTES})",
                                    doc.id,
                                    body.len()
                                ),
                            )
                            .at(&manifest_label, doc_path),
                        );
                    }
                    docs.insert(doc.id.clone(), body);
                }
            }

            if pack_issues.iter().any(Issue::is_error) {
                issues.extend(pack_issues);
                continue;
            }

            let version = match Version::parse(&manifest.version) {
                Ok(version) => version,
                Err(err) => {
                    issues.push(
                        Issue::error(
                            codes::SCHEMA,
                            format!("invalid semver version `{}`: {err}", manifest.version),
                        )
                        .at(&manifest_label, "version"),
                    );
                    continue;
                }
            };

            packs.insert(
                manifest.id.clone(),
                LoadedPack {
                    manifest,
                    version,
                    docs,
                    label,
                    warnings,
                },
            );
        }

        if !issues.is_empty() {
            return Err(Failure::new(issues));
        }
        Ok(Self { packs })
    }

    #[must_use]
    pub fn get(&self, id: &str) -> Option<&LoadedPack> {
        self.packs.get(id)
    }

    /// Pack ids sorted alphabetically.
    #[must_use]
    pub fn ids_sorted(&self) -> Vec<&str> {
        let mut ids: Vec<&str> = self.packs.keys().map(String::as_str).collect();
        ids.sort_unstable();
        ids
    }

    /// Packs sorted by id.
    pub fn iter_sorted(&self) -> impl Iterator<Item = &LoadedPack> {
        let mut packs: Vec<&LoadedPack> = self.packs.values().collect();
        packs.sort_by(|a, b| a.manifest.id.cmp(&b.manifest.id));
        packs.into_iter()
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.packs.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.packs.is_empty()
    }
}

#[cfg(test)]
pub(crate) mod test_support {
    use super::{LoadedPack, Registry};
    use crate::model::pack::PackManifest;
    use crate::yaml;
    use indexmap::IndexMap;
    use semver::Version;

    /// Build a `LoadedPack` from manifest YAML; docs use inline bodies or a
    /// placeholder body (`# <id>`) for file docs.
    pub(crate) fn pack(manifest_yaml: &str) -> LoadedPack {
        let manifest: PackManifest =
            yaml::parse(manifest_yaml, "test/pack.yaml").expect("test manifest must parse");
        let issues = manifest.validate("test/pack.yaml");
        assert!(
            !issues.iter().any(crate::issue::Issue::is_error),
            "invalid test manifest: {issues:?}"
        );
        let version = Version::parse(&manifest.version).expect("test manifest semver");
        let mut docs = IndexMap::new();
        for doc in &manifest.docs {
            let body = doc
                .body
                .clone()
                .unwrap_or_else(|| format!("# {}\n", doc.id));
            docs.insert(doc.id.clone(), body);
        }
        LoadedPack {
            label: format!("test/{}", manifest.id),
            manifest,
            version,
            docs,
            warnings: Vec::new(),
        }
    }

    /// Build a registry from already loaded packs.
    pub(crate) fn registry_from(packs: Vec<LoadedPack>) -> Registry {
        let mut map = IndexMap::new();
        for loaded in packs {
            map.insert(loaded.manifest.id.clone(), loaded);
        }
        Registry { packs: map }
    }

    /// Build a registry from manifest YAML strings.
    pub(crate) fn registry(manifests: &[&str]) -> Registry {
        registry_from(manifests.iter().map(|manifest| pack(manifest)).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::pack::Category;

    #[test]
    fn builtin_registry_has_seed_packs() {
        let registry = Registry::builtin().expect("builtin packs must load");
        assert_eq!(
            registry.ids_sorted(),
            vec!["flutter", "postgres", "rust", "typescript"]
        );
        assert_eq!(registry.len(), 4);
        assert!(!registry.is_empty());
    }

    #[test]
    fn builtin_pack_ids_match_directories() {
        let registry = Registry::builtin().expect("builtin packs must load");
        let iterated: Vec<String> = registry
            .iter_sorted()
            .map(|p| p.manifest.id.clone())
            .collect();
        assert_eq!(iterated, registry.ids_sorted());
    }

    #[test]
    fn builtin_packs_have_clean_manifests_and_docs() {
        let registry = Registry::builtin().expect("builtin packs must load");
        for pack in registry.iter_sorted() {
            let manifest = &pack.manifest;
            assert!(
                pack.warnings.is_empty(),
                "unexpected warnings in {}: {:?}",
                manifest.id,
                pack.warnings
            );
            assert!(
                manifest
                    .validate(&format!("builtin/{}/pack.yaml", manifest.id))
                    .is_empty(),
                "schema issues in {}",
                manifest.id
            );
            assert!(!manifest.docs.is_empty(), "{} has no docs", manifest.id);
            for doc in &manifest.docs {
                let body = pack.doc_body(&doc.id).expect("doc body loaded");
                assert!(
                    !body.trim().is_empty(),
                    "empty doc {}/{}",
                    manifest.id,
                    doc.id
                );
            }
        }
    }

    #[test]
    fn seed_categories_cover_multiple_domains() {
        let registry = Registry::builtin().expect("builtin packs must load");
        let category = |id: &str| registry.get(id).map(|p| p.manifest.category);
        assert_eq!(category("rust"), Some(Category::Language));
        assert_eq!(category("typescript"), Some(Category::Language));
        assert_eq!(category("flutter"), Some(Category::Mobile));
        assert_eq!(category("postgres"), Some(Category::Database));
    }
}
