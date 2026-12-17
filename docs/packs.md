# Authoring packs

A pack is a reusable card for one slice of a stack (a language, a framework, a
database, a tool). Built-in packs live under `packs/` and are embedded into the
`mazo` binary at compile time.

## Layout

```text
packs/<id>/
  pack.yaml
  docs/<topic>.md
```

- `pack.yaml` is required; `pack.yml` is not read.
- `id` must match the directory name, be kebab-case
  (`^[a-z][a-z0-9]*(-[a-z0-9]+)*$`) and at most 32 characters.

## `pack.yaml`

```yaml
id: example
version: 1.0.0              # semver MAJOR.MINOR.PATCH
title: Example              # 1..=48 chars, single line
category: language          # language|backend|frontend|mobile|cli|tui|database|infra|tooling
description: One-line pack description.   # 1..=140 chars
tags: [example, demo]       # optional, <= 8 tags, each <= 24 chars
tools:                      # optional, <= 20 tools
  tool-name:
    bin: real-binary        # optional; defaults to the tool name
    version: ">=1.5"        # optional semver requirement; ALWAYS QUOTE IT
    why: Why the tool is needed.   # required, <= 120 chars
    install:                # optional; manager -> exact shell command
      mise: mise use -g example@latest
      brew: brew install example
commands:                   # optional, <= 30 commands
  build:
    desc: Build the project.       # required, <= 100 chars
    run: example build             # required, single line; {{vars.x}} allowed
rules:                      # optional, <= 12 rules, each <= 200 chars
  - "Quote rules that contain ': ' or ' #'."
docs:                       # optional, <= 12 topics with unique ids
  - id: guide
    summary: One-line summary of the guide.   # required, <= 120 chars
    file: docs/guide.md        # XOR body; relative path inside the pack
  - id: checklist
    summary: Short inline checklist.
    body: |
      # Checklist
      - Inline markdown is allowed.
```

### YAML gotchas

- Quote version requirements: `version: ">=1.85"`. Unquoted `>` starts a folded
  block scalar and `>=1.85` fails to parse.
- Quote any rule, description or summary containing `: ` (colon + space) or
  ` #` (space + hash): plain scalars would otherwise become a mapping or lose
  the rest of the text to a comment.
- Versions (`1.2.3`) are three-part semver; `1.2` is an error.

### Validation limits

All limits are **errors** with code `schema` unless noted:

| Field | Limit |
|---|---|
| `id`, tool names, command ids, doc ids | kebab-case, ≤ 32 chars |
| `title` | 1..=48 chars, single line |
| `description` | 1..=140 chars, single line |
| `tags` | ≤ 8 tags, each 1..=24 chars, single line |
| `tools` | ≤ 20; `bin` ≤ 64 chars no whitespace; `why` 1..=120 chars; `version` a valid semver requirement; `install` keys without whitespace, commands single line non-empty |
| `commands` | ≤ 30; `desc` 1..=100 chars; `run` non-empty single line |
| `rules` | ≤ 12, each 1..=200 chars, single line |
| `docs` | ≤ 12, unique ids; `summary` 1..=120 chars; exactly one of `file`/`body`; `file` a safe relative path (no leading `/`, no `\`, no `..`, no empty segments); `body` non-empty |
| doc body size | warning `doc-large` above 12 KiB |

Doc loading errors use code `doc-io`: missing file, empty file, invalid UTF-8,
or a path outside the pack.

## Writing docs for agents

- English, imperative, terse. 30–80 lines per topic. Start with `# Title`.
- Put non-negotiable rules in `rules` (they appear in every `brief`); put
  explanations, snippets and workflows in `docs/<topic>.md`.
- Docs are loaded only on demand (`mazo docs <pack>/<topic>`), so avoid
  repeating pack-wide information across topics.
- Do not document commands or flags you have not verified. In F0 docs describe
  the raw command (for example `cargo test --workspace`); F1 will switch them
  to `mazo run <id>` once `run` exists.

## Recipes and variables

- `run` is a single-line POSIX shell command template (executed by `mazo run`
  from F1 onwards).
- `{{vars.<name>}}` placeholders are replaced in one pass with project `vars`.
  Names are lowercase letters, digits, `-` or `_`, max 32 chars (`api_crate`,
  `db-url`). Values are inserted literally and are not re-expanded.
- Undefined variable → `unknown-var`; malformed placeholder → `bad-placeholder`;
  variable defined but unused → warning `unused-var`.
- Secrets never belong in `mazo.yaml`. Read them from the environment inside
  the recipe: `psql "${DATABASE_URL:?DATABASE_URL is not set}"`.

## Versioning

- `version` is semver. Editing docs or rules is a patch/minor bump; changing a
  pack's schema or meaning is a major bump.
- Built-in packs ship with the binary. F2 adds an external registry and a
  lockfile that pin pack version + content hash.
