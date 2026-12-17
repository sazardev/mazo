# Design decisions (F0)

Short records for choices that are not obvious from the code.

## 0001 — YAML parser: `serde-saphyr` 3.1

Options considered: `serde-saphyr` (active, panic-free, direct-to-struct, precise
errors with line/column, budget controls) and `serde_yaml_ng` (fork of the
deprecated `serde_yaml`). Chosen: `serde-saphyr`.

All coupling lives in `src/yaml.rs`: it strips a UTF-8 BOM and formats errors as
`file:line:col: message`. Data-shaped failures (`SerdeUnknownField`,
`SerdeMissingField`, shape mismatches, duplicate keys, `NullIntoString`, ...)
map to code `schema`; parser failures map to `yaml-syntax`. `without_snippet()`
keeps messages on one line; tests cover the mapping.

## 0002 — Commands are objects, always

Every recipe (pack `commands`, project `commands`, `overrides.commands`) is a
mapping, never a bare string. One shape means one validation path and no
ambiguity between "description missing" and "run missing". Overrides may set
`run`, `desc`, or both; an empty override is `override-empty`.

## 0003 — Variable names allow `snake_case`

Pack, doc, command and tool IDs are kebab-case (`is_valid_id`). Project
variable names use `is_valid_var_name`, which also accepts `_` (`api_crate`),
because snake_case is the natural convention for YAML config values.
Placeholders stay `{{vars.<name>}}`.

## 0004 — Warnings travel with the result

`resolve` returns `ResolvedStack { ..., warnings }` on success; on failure it
puts every collected error and warning in `Failure.issues`. `brief`, `docs`,
etc. ignore warnings; `validate` prints them and exits 0 when there are only
warnings (summary on stderr, stdout empty).

## 0005 — Project label is explicit in resolution

`resolve(project, project_label, registry)` takes the display label of the
project file, so issues point at `../mazo.yaml` (or the `--file` argument)
instead of a hardcoded name. Labels are relative to the current directory unless
the user passed an absolute `--file`.

## 0006 — English for everything agents read

CLI output, diagnostics and pack docs are English; the conversation with the
user is Spanish. `agent.lang` exists in the schema but only `en` is accepted in
F0. Translations are backlog.

## 0007 — Test tooling: std process + insta only

Integration tests spawn the binary with `std::process::Command` and
`env!("CARGO_BIN_EXE_mazo")`, build fixtures with `tempfile`, and snapshot with
`insta`. `assert_cmd` and `predicates` were in the original dependency list but
removed because they added nothing over std + insta.

## 0008 — Local commands cannot shadow pack commands

A project `commands.<id>` colliding with a pack command is an error
(`command-collision`); replacing a pack recipe must be explicit through
`overrides.commands.<id>`. Overrides also resolve cross-pack conflicts: the
override is applied once, in place of the first pack definition, and the other
pack definitions of that id are skipped.

## 0009 — Resolution order details

Command order = pack order (declaration order inside each pack, overrides in
place), then local project commands. Docs keep pack order, then topic order.
Rules are trimmed, deduplicated by exact match, and keep order. Tools merge by
name: identical redeclarations merge their pack list; differing ones keep the
first definition and emit warning `tool-redeclared`.

## 0010 — Inclusive error slices for built-in packs

`include_dir::Dir::get_file` resolves paths relative to the embedded root, not
relative to a nested `Dir`. The registry therefore looks up
`<id>/pack.yaml` and `<id>/<doc-file>`. Pack docs must never escape the pack
directory (`is_safe_rel_path`).

## 0011 — Clippy pedantic with three allows

`missing_errors_doc`, `format_push_string` and `too_many_lines` are allowed in
`Cargo.toml` (pure style noise for this CLI). Everything else in `all` +
`pedantic` is a warning, and CI denies warnings (`-D warnings`).

## 0012 — Seed docs stay truthful per phase

Pack docs must not mention commands that do not exist yet. F0 docs describe the
raw commands (`cargo test --workspace`, `psql "$DATABASE_URL" -c '\dt'`); F1
will update them to `mazo run <id>` when `run` lands.

## 0013 — `mazo init` is explicit and deterministic

`--stacks` is required (`--stacks rust,postgres`), ids are validated against the
builtin registry, duplicates and empty entries are errors, and the file is
written atomically (temp file + rename). Existing files are never overwritten
without `--force`.
