# Mazo

> Your stack, dealt to your coding agent.

<p align="center">
  <a href="https://github.com/sazardev/mazo/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/sazardev/mazo/actions/workflows/ci.yml/badge.svg" /></a>
  <a href="LICENSE-MIT"><img alt="License: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg" /></a>
  <img alt="Rust edition 2024" src="https://img.shields.io/badge/rust-edition%202024-orange.svg" />
  <a href="docs/roadmap.md"><img alt="Status: F0 complete" src="https://img.shields.io/badge/status-F0%20complete-blue.svg" /></a>
  <a href="docs/roadmap.md"><img alt="Roadmap: 1 of 4 phases done" src="https://img.shields.io/badge/roadmap-1%20of%204%20phases%20done-orange.svg" /></a>
</p>

Mazo is a single-binary Rust CLI that reads `mazo.yaml` and hands a coding agent
(or you) exactly what it needs to work on a stack: required tools, runnable
recipes, non-negotiable rules, and on-demand documentation — with as few tokens
as possible.

Each stack is a **pack** (a card); the project picks which cards it plays.

## Status

**F0 (core) is done.** Available commands: `init`, `list`, `show`, `brief`,
`docs`, `validate`.

| Phase | Scope | Status |
|---|---|---|
| **F0 — Core** | `init`, `list`, `show`, `brief`, `docs`, `validate`; 4 embedded packs | ✅ Done |
| **F1 — Execution & health** | `run` (output compaction, `--raw`, `--json`), `doctor`, `install` | ⏳ Next |
| **F2 — Agents, registry & updates** | Lockfile, external registry, `sync` (AGENTS.md block + skills), `update`, `outdated` | Planned |
| **F3 — MCP** | `mcp` stdio server, `mcp-config` snippets | Planned |

The full step-by-step plan (contracts, per-step Definition of Done, risks) lives
in [docs/roadmap.md](docs/roadmap.md).

## Why

- **Progressive disclosure.** `mazo brief` is the only context an agent needs up
  front (~30 lines). Details live in `mazo docs <pack>/<topic>` and are printed
  only when asked for.
- **Deterministic and quiet.** Same input, same bytes: no colors, no timestamps,
  no absolute paths, no decorative output.
- **Offline-first.** Packs are embedded in the binary; nothing touches the
  network.
- **Guardrails for pack authors.** Hard limits on titles, descriptions,
  summaries, rules, and doc counts keep pack content terse.

## Quickstart

```sh
cargo install --path .        # or: cargo build --release && ./target/release/mazo
cd my-project
mazo init --stacks rust,postgres
mazo validate
mazo brief
mazo docs
mazo docs rust/errors
mazo show postgres
mazo list
```

Example `mazo brief` (from `tests/fixtures/project/mazo.yaml`):

```text
stack: rust, postgres
tools: cargo (>=1.85), rustfmt, cargo-clippy, psql (>=15)
commands:
  build        Build the whole workspace, including tests and examples.  ->  cargo build --workspace --all-targets
  check        Type-check the workspace without producing binaries.  ->  cargo check --workspace --all-targets
  test         Run all workspace tests and doctests.  ->  cargo test --workspace
  lint         Run Clippy on all targets with warnings as errors.  ->  cargo clippy --workspace --all-targets -- -D warnings
  fmt          Check formatting without rewriting files.  ->  cargo fmt --all -- --check
  fmt-write    Format the whole workspace in place.  ->  cargo fmt --all
  db-shell     Open a psql shell against DATABASE_URL.  ->  psql "${DATABASE_URL:?DATABASE_URL is not set}"
  db-tables    List tables in the search path.  ->  psql "${DATABASE_URL:?DATABASE_URL is not set}" -c '\dt'
  db-describe  List tables, views, and their columns.  ->  psql "${DATABASE_URL:?DATABASE_URL is not set}" -c '\d'
  dev          Run the API locally.  ->  cargo run -p api
rules:
  - Run checks in order: fmt, clippy with -D warnings, then tests.
  - Use thiserror for library errors; do not use unwrap or expect in production code.
  - Keep unit tests in the same file under #[cfg(test)].
  - Pin the toolchain in rust-toolchain.toml and stay on edition 2024.
  - Treat applied migrations as immutable; change schema with a new migration.
  - Index every foreign key column used in joins.
  - Run EXPLAIN (ANALYZE, BUFFERS) on hot-path queries before merging changes.
  - Never concatenate user input into SQL; use parameterized queries.
docs (mazo docs <pack>/<topic>):
  rust/errors            Error conventions and Result usage.
  rust/testing           Where tests live and how to run them.
  rust/layout            Workspace layout, lints, and release profile.
  postgres/migrations    Migration workflow, naming, and safety.
  postgres/query-review  Indexing, EXPLAIN, and transaction rules.
```

## Commands

| Command | What it does |
|---|---|
| `mazo init --stacks <ids> [--force]` | Create a starter `mazo.yaml` with the given packs. |
| `mazo list [--installed] [--json]` | List available packs (or only those selected by the project). |
| `mazo show <pack> [--json]` | Show a pack summary: tools, commands, rules, doc topics (no doc bodies). |
| `mazo brief` | Print the minimal project context: stack, tools, commands with their real command line, rules, docs index. |
| `mazo docs [<ref>]` | Without `ref`, list topics. With `ref` (`pack/topic` or a unique topic id), print that topic body only. |
| `mazo validate [--json]` | Validate `mazo.yaml` and the selected packs. Exit 1 on errors; warnings alone exit 0. |

Global option: `--file <PATH>` selects the project file explicitly (before or
after the subcommand). Without it, mazo searches `mazo.yaml` in the current
directory and then in each parent directory.

Exit codes: `0` success · `1` validation/user error · `2` clap usage error.
Data goes to stdout; diagnostics go to stderr. Output is never colorized and
exits cleanly on a closed pipe (`mazo brief | head`).

## `mazo.yaml`

```yaml
version: 1
stacks: [rust, postgres]          # pack ids, order matters for output
vars:
  api_crate: api                  # referenced as {{vars.api_crate}} in recipes
agent:                            # validated now, consumed by sync in F2
  targets: [opencode, claude, codex]
  budget: 120                     # 20..=500 lines for the AGENTS.md block
  lang: en                        # only "en" in F0
commands:                         # project-local recipes (new ids only)
  dev:
    desc: Run the API locally.
    run: cargo run -p {{vars.api_crate}}
overrides:                        # replace a pack recipe's run and/or desc
  commands:
    test:
      desc: Run all workspace tests and doctests.
```

- Every recipe is an object `{desc, run}`; unknown fields are errors.
- `{{vars.<name>}}` placeholders are replaced in a single pass inside `run`.
  Variable names are lowercase letters/digits with `-` or `_` (`api_crate`,
  `db-url`), max 32 chars. Values are inserted literally (no re-expansion).
- `overrides.commands.<id>` applies once, in place of the pack command. It can
  set `run`, `desc`, or both. Overrides also resolve conflicts when two packs
  define the same command id.
- Local `commands` cannot reuse an existing pack command id
  (`command-collision`); use `overrides` to replace one.
- Do not store secrets in `mazo.yaml`: reference environment variables in
  recipes instead (`"${DATABASE_URL:?DATABASE_URL is not set}"`).

## Built-in packs (embedded)

| Pack | Category | Covers |
|---|---|---|
| `rust` | language | cargo, rustfmt, clippy, fmt/clippy/test recipes, error and testing conventions |
| `flutter` | mobile | pub get, analyze, test, format; widget test and composition rules |
| `typescript` | language | node, pnpm, typecheck/lint/format/test; strict mode and Vitest rules |
| `postgres` | database | psql recipes driven by `DATABASE_URL`; migrations and query review rules |

## Validation and JSON

`validate` checks the project file, selected pack manifests, variable
interpolation, overrides, and command conflicts. Diagnostics carry a stable code
(`schema`, `yaml-syntax`, `unknown-pack`, `duplicate-stack`, `command-conflict`,
`override-unknown`, `override-empty`, `command-collision`, `unknown-var`,
`bad-placeholder`, `unused-var`, `tool-redeclared`, `io`, `project-not-found`,
`unknown-topic`, `ambiguous-topic`).

`list --json`, `show <pack> --json` and `validate --json` print one compact JSON
line on stdout:

```json
{"ok":true,"project":"mazo.yaml","packs":["rust","postgres"],"issues":[]}
```

## Language

CLI output, diagnostics and pack docs are in English. `agent.lang` is reserved
for future translations; F0 only accepts `en`.

## Roadmap

Progress badges at the top of this README are updated as each phase lands; the
detailed engineering plan lives in [docs/roadmap.md](docs/roadmap.md).

- **F0 — core (done):** project file, embedded packs, resolution, validation,
  `init` / `list` / `show` / `brief` / `docs` / `validate`.
- **F1 — execution and health (next):** `run` (compact output, `--raw`, `--json`,
  `--print`), `doctor` (binary + version checks), `install` (plan, `--dry-run`,
  `--yes`).
- **F2 — agents, registry and updates:** external registry (git or local) with
  lockfile, `sync` (managed AGENTS.md block + one skill per pack + manifest),
  `update`, `outdated`.
- **F3 — MCP:** `mcp` stdio server and `mcp-config` snippets per agent.

## Contributing

Issues and pull requests are welcome. Before opening a PR:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Read [AGENTS.md](AGENTS.md) first: it lists the repo invariants (English, terse,
deterministic output; pure renderers; stable error codes) and how to add a pack
or a command. Snapshots use `insta`; accept intentional changes with
`INSTA_UPDATE=always cargo test` and review the diff.

## Development

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

CI runs the same gates on every push and pull request
([.github/workflows/ci.yml](.github/workflows/ci.yml)). See
[docs/packs.md](docs/packs.md) for authoring packs,
[docs/decisions.md](docs/decisions.md) for design decisions, and
[docs/roadmap.md](docs/roadmap.md) for the full roadmap.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.
