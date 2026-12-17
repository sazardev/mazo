# AGENTS.md

Compact repo guide — every line is something an agent would miss without it.

## Build / Test / Lint

```sh
cargo build
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings   # CI gate: warnings are errors
cargo test                                   # unit + integration (tests/cli_f0.rs)
INSTA_UPDATE=always cargo test               # accept intentional snapshot changes
cargo test --lib <name>                      # single unit test by substring
cargo test --test cli_f0 <name>              # single integration test by substring
```

Order: fmt → clippy → test. Toolchain pinned in `rust-toolchain.toml` (stable +
rustfmt + clippy).

## Layout

- `src/cli.rs` — clap definitions only (no logic).
- `src/lib.rs` — `execute(cli, cwd) -> CmdOutput`; dispatches, never prints.
- `src/main.rs` — parses CLI, writes stdout/stderr, maps exit codes, handles
  `BrokenPipe` (silent exit 0).
- `src/issue.rs` — `Issue`, `Failure`, stable diagnostic codes in `codes`.
- `src/yaml.rs` — the only file naming `serde-saphyr`. Strips BOM, formats
  errors as `file:line:col: message`, maps data errors to `schema` and parser
  errors to `yaml-syntax`.
- `src/model/{pack,project,resolved,ids}.rs` — serde types (`deny_unknown_fields`),
  schema validation (collects every issue), ID/path rules, resolved types.
- `src/model/mod.rs` — `is_safe_rel_path` + shared field validators.
- `src/registry.rs` — embedded packs (`include_dir!("$CARGO_MANIFEST_DIR/packs")`);
  validates at load, loads doc bodies, stores per-pack warnings. `include_dir`
  lookups take paths relative to `packs/` (`"<id>/pack.yaml"`).
- `src/resolve.rs` — deterministic merge: `resolve(project, project_label, registry)`;
  overrides in place, local commands last, interpolation, tool merge, rules dedupe.
- `src/render/*` — pure renderers (`brief`, `docs`, `list`, `show`, `validate`);
  no fs/env/stdout.
- `src/project.rs` — `mazo.yaml` discovery (`--file` wins, else cwd → ancestors);
  labels are relative to cwd (`../mazo.yaml`).
- `src/init.rs` — `mazo init`; atomic write (temp file + rename).
- `packs/<id>/{pack.yaml,docs/*.md}` — seed packs embedded in the binary.
- `tests/cli_f0.rs`, `tests/fixtures/project/mazo.yaml`, `tests/snapshots/` —
  integration tests, fixture, insta snapshots (`cli_f0__<name>.snap`).
- `docs/roadmap.md` — full F0–F3 plan with live status; `README.md` carries the
  status table and badges. Update both when a phase or step completes.
- `.github/workflows/ci.yml` — fmt + clippy + test + release build on push/PR.
- `LICENSE-MIT`, `LICENSE-APACHE` — dual license (MIT OR Apache-2.0).

## Invariants

- Output: English, deterministic, no ANSI/colors, no timestamps, no absolute
  paths (unless the user passed one via `--file`), final newline, no trailing
  whitespace, no decorative blank lines.
- stdout = data; stderr = issues. Exit `0` ok / `1` user or validation error /
  `2` clap usage error.
- Every user-facing failure is an `Issue` with a stable code; renaming a code is
  breaking. `Failure.issues` may include warnings; `validate` exits 1 only on
  errors, 0 with warnings (summary goes to stderr).
- `resolve` and `render` are pure. Use `IndexMap`/`Vec` order for anything that
  is printed; never iterate a `HashMap` for output.
- `mazo.yaml` and `pack.yaml` reject unknown fields. Omitted `agent:` fields use
  defaults (targets = all three, budget 120, lang `en`).
- Packs in YAML: quote version requirements (`">=1.85"`); quote rules/summaries
  containing `: ` or ` #` (otherwise YAML parses a mapping or a comment).
- Packs: every recipe is an object `{desc, run}`; docs use `file:` XOR `body:`;
  doc `file` must be a safe relative path inside the pack.
- `brief` must stay ≤ 30 lines for `tests/fixtures/project` (test asserts it);
  it never prints `vars` values on their own (they appear only where a recipe
  uses them).
- Secrets never go in `mazo.yaml`; recipes read environment variables
  (`${DATABASE_URL:?DATABASE_URL is not set}`).
- F0: no network, no command execution; only `init` writes files.
- Pack docs must not mention commands that do not exist yet (no `mazo run` in
  F0 docs; F1 updates them when `run` lands).
- `Cargo.toml` clippy allows: `missing_errors_doc`, `format_push_string`,
  `too_many_lines` (everything else in `all` + `pedantic` is a warning).
- Never commit or push without the user asking; never hand-edit `Cargo.lock`.

## Adding or changing a pack

1. Create `packs/<id>/pack.yaml` (see `docs/packs.md`) and `packs/<id>/docs/*.md`.
2. `id` must equal the directory name and be kebab-case (≤ 32 chars).
3. Verify commands and install hints against official docs or real `--help`
   output; do not invent flags.
4. Run `cargo test`; `builtin_packs_have_clean_manifests_and_docs` validates
   seed pack schema and docs.
5. If output changes, regenerate snapshots (`INSTA_UPDATE=always cargo test`)
   and review every diff in `tests/snapshots/`.

## Adding a command (pattern used by F0)

1. Add the variant and flags in `src/cli.rs`.
2. Add pure renderers in `src/render/<name>.rs` with unit tests.
3. Add a handler in `src/lib.rs` returning `CmdOutput` (or `Err(Failure)`).
4. Add integration tests in `tests/cli_f0.rs` (snapshots for human output,
   parsed JSON for `--json`, exit codes and stdout/stderr separation).
5. Update `README.md`, this file and the roadmap impact.
