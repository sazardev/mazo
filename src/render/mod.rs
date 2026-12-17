//! Pure renderers: `ResolvedStack` / `Registry` / `Issue` -> `String`.
//!
//! Renderers never touch the filesystem, the environment or stdout. Output is
//! deterministic, plain ASCII (plus `·` in the `show` header), without colors
//! or decorative blank lines.

pub mod brief;
pub mod docs;
pub mod list;
pub mod show;
pub mod validate;

use serde::Serialize;

/// Serialize a value as a single compact JSON line terminated by `\n`.
pub(crate) fn json_line<T: Serialize>(value: &T) -> String {
    match serde_json::to_string(value) {
        Ok(mut rendered) => {
            rendered.push('\n');
            rendered
        }
        Err(_) => String::from("{}\n"),
    }
}
