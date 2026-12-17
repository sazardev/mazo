# Error handling

- Libraries return a typed error enum built with `thiserror`; binaries may add
  context at the boundary where they report to the user.
- Never use `unwrap` or `expect` in production code. Use `?`, `ok_or`, or an
  explicit `match`.
- Keep error enums small: one variant per failure mode the caller can react
  to. Do not expose third-party error types in public APIs; convert them with
  `#[from]` or `#[source]`.
- Error messages are lowercase, have no trailing period, and say what failed
  and why: `failed to read config {path}: {source}`.
- Do not log and return the same error. Log once at the boundary where the
  error is handled.

```rust
#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    #[error("failed to read config {path}")]
    Read {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("invalid config: {0}")]
    Invalid(String),
}

pub fn load(path: &str) -> Result<String, LoadError> {
    std::fs::read_to_string(path).map_err(|source| LoadError::Read {
        path: path.to_string(),
        source,
    })
}
```

Mapping errors to process exit codes at the binary boundary:

```rust
fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            std::process::ExitCode::FAILURE
        }
    }
}
```
