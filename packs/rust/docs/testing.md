# Testing

- Put unit tests in the same file as the code, inside
  `#[cfg(test)] mod tests { use super::*; ... }`.
- Name test functions after the behavior, not the function under test:
  `rejects_empty_name`, not `test_validate_1`.
- Each test sets up its own data and asserts one behavior; prefer small pure
  functions that need no mocking.
- Integration tests that exercise the public crate API or the binary go in
  `tests/` and run with `cargo test --workspace`.
- `cargo test --workspace` runs the whole workspace. Run a single crate with
  `cargo test -p <crate>` and a single test with
  `cargo test -p <crate> <name>`.
- Every bug fix comes with a regression test that fails without the fix.
- Do not add sleeps or retries to make tests pass; make the code deterministic
  or inject the clock.
- Doc tests count: keep public examples compiling and short.
