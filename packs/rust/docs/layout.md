# Workspace layout

- One workspace at the repository root with `resolver = "3"` and
  `edition = "2024"` for every crate.
- Put application code under `crates/<name>`; keep
  `[workspace.dependencies]` as the single place where dependency versions
  live, and reference them with `{ workspace = true }`.
- Pure domain logic lives in a library crate with no I/O. Binaries are thin:
  parse arguments, call the library, format output, map errors to exit codes.
- Workspace lints: `unsafe_code = "forbid"`, `clippy::all = "warn"`,
  `clippy::pedantic = "warn"`. CI runs Clippy with `-D warnings`.
- Release profile: `lto = true`, `codegen-units = 1`, `strip = true`; keep
  `panic = "abort"` only when nothing relies on unwinding.
- Ship a `rust-toolchain.toml` pinning `stable` with `rustfmt` and `clippy`.
- Before adding a dependency, check whether a crate already in the workspace
  solves the problem and note the reason in the commit or pull request.
