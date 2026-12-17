//! Resolved stack: the merged, deterministic view of the project and its packs.

use indexmap::IndexMap;
use semver::{Version, VersionReq};

use crate::issue::Issue;
use crate::model::pack::Category;

/// Where a resolved command came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Origin {
    Pack(String),
    Override,
    Project,
}

/// A pack selected by the project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedPack {
    pub id: String,
    pub version: Version,
    pub title: String,
    pub category: Category,
    pub description: String,
}

/// A merged tool requirement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedTool {
    pub name: String,
    pub bin: String,
    pub version: Option<VersionReq>,
    pub version_raw: Option<String>,
    pub why: String,
    pub install: IndexMap<String, String>,
    /// Packs that declared the same (first) definition of this tool.
    pub packs: Vec<String>,
}

/// A resolved recipe with variables already interpolated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedCommand {
    pub id: String,
    pub desc: String,
    pub run: String,
    pub origin: Origin,
}

/// A documentation topic with its body loaded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedDoc {
    pub pack: String,
    pub topic: String,
    pub summary: String,
    pub body: String,
}

/// Fully resolved project context.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedStack {
    pub packs: Vec<ResolvedPack>,
    pub vars: IndexMap<String, String>,
    pub tools: Vec<ResolvedTool>,
    pub commands: Vec<ResolvedCommand>,
    pub rules: Vec<String>,
    pub docs: Vec<ResolvedDoc>,
    /// Non-fatal issues found while resolving (unused vars, redeclared tools...).
    pub warnings: Vec<Issue>,
}
