//! Command-line interface definition (clap).

use std::path::PathBuf;

use clap::{Parser, Subcommand};

/// Stack context and tools for coding agents.
#[derive(Debug, Parser)]
#[command(
    name = "mazo",
    version,
    about = "Stack context and tools for coding agents."
)]
pub struct Cli {
    /// Path to mazo.yaml (defaults to searching the current directory and its parents)
    #[arg(long, global = true, value_name = "PATH")]
    pub file: Option<PathBuf>,

    #[command(subcommand)]
    pub command: Command,
}

/// Subcommands available in F0.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Create a starter mazo.yaml
    Init {
        /// Comma-separated pack ids (for example: rust,postgres)
        #[arg(long, value_name = "IDS")]
        stacks: String,
        /// Overwrite an existing mazo.yaml
        #[arg(long)]
        force: bool,
    },
    /// List available packs
    List {
        /// Only show packs selected in mazo.yaml
        #[arg(long)]
        installed: bool,
        /// Output JSON
        #[arg(long)]
        json: bool,
    },
    /// Show a pack summary
    Show {
        /// Pack id
        pack: String,
        /// Output JSON
        #[arg(long)]
        json: bool,
    },
    /// Print the minimal project context
    Brief,
    /// List documentation topics or print one topic
    Docs {
        /// pack/topic, or a topic id that is unique across the selected packs
        reference: Option<String>,
    },
    /// Validate mazo.yaml and the selected packs
    Validate {
        /// Output JSON
        #[arg(long)]
        json: bool,
    },
}
