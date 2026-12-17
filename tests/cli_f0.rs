//! Integration tests for the F0 CLI surface.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_mazo");
const FIXTURE_PROJECT: &str = include_str!("fixtures/project/mazo.yaml");

const RUST_AND_TYPESCRIPT_WITH_OVERRIDES: &str = r"
version: 1
stacks: [rust, typescript]
overrides:
  commands:
    test:
      desc: Run Rust workspace tests.
      run: cargo test --workspace
    lint:
      desc: Lint Rust with Clippy.
      run: cargo clippy --workspace --all-targets -- -D warnings
";

fn mazo(dir: &Path, args: &[&str]) -> Output {
    Command::new(BIN)
        .current_dir(dir)
        .args(args)
        .output()
        .expect("spawn mazo")
}

fn stdout(out: &Output) -> String {
    String::from_utf8(out.stdout.clone()).expect("stdout is UTF-8")
}

fn stderr(out: &Output) -> String {
    String::from_utf8(out.stderr.clone()).expect("stderr is UTF-8")
}

fn code(out: &Output) -> i32 {
    out.status.code().expect("process exited with a code")
}

fn project_dir() -> TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    fs::write(dir.path().join("mazo.yaml"), FIXTURE_PROJECT).expect("write fixture");
    dir
}

fn write_project(dir: &Path, yaml: &str) {
    fs::write(dir.join("mazo.yaml"), yaml).expect("write mazo.yaml");
}

fn validate_yaml(yaml: &str) -> (i32, String, String) {
    let dir = tempfile::tempdir().expect("tempdir");
    write_project(dir.path(), yaml);
    let out = mazo(dir.path(), &["validate"]);
    (code(&out), stdout(&out), stderr(&out))
}

#[test]
fn init_then_all_navigation_commands_work() {
    let dir = tempfile::tempdir().expect("tempdir");

    let out = mazo(dir.path(), &["init", "--stacks", "rust,postgres"]);
    assert_eq!(code(&out), 0, "{}", stderr(&out));
    assert_eq!(stderr(&out), "");
    insta::assert_snapshot!("init_created", stdout(&out));
    let created = fs::read_to_string(dir.path().join("mazo.yaml")).expect("mazo.yaml");
    insta::assert_snapshot!("init_file", created);

    let out = mazo(dir.path(), &["validate"]);
    assert_eq!(code(&out), 0, "{}", stderr(&out));
    assert_eq!(stderr(&out), "");
    insta::assert_snapshot!("init_validate", stdout(&out));

    let out = mazo(dir.path(), &["brief"]);
    assert_eq!(code(&out), 0, "{}", stderr(&out));
    assert_eq!(stderr(&out), "");
    insta::assert_snapshot!("init_brief", stdout(&out));

    let out = mazo(dir.path(), &["docs", "rust/errors"]);
    assert_eq!(code(&out), 0, "{}", stderr(&out));
    assert!(stdout(&out).starts_with("# Error handling\n"));
    assert!(stdout(&out).ends_with('\n'));

    let out = mazo(dir.path(), &["show", "rust"]);
    assert_eq!(code(&out), 0, "{}", stderr(&out));
    insta::assert_snapshot!("init_show_rust", stdout(&out));

    let out = mazo(dir.path(), &["list"]);
    assert_eq!(code(&out), 0, "{}", stderr(&out));
    insta::assert_snapshot!("list_all", stdout(&out));
}

#[test]
fn fixture_brief_is_terse_and_deterministic() {
    let dir = project_dir();
    let first = mazo(dir.path(), &["brief"]);
    let second = mazo(dir.path(), &["brief"]);
    assert_eq!(code(&first), 0, "{}", stderr(&first));
    assert_eq!(stderr(&first), "");

    let brief = stdout(&first);
    assert_eq!(brief, stdout(&second), "brief must be deterministic");
    assert_eq!(
        brief,
        stdout(&mazo(dir.path(), &["--file", "mazo.yaml", "brief"])),
        "--file before the subcommand"
    );
    assert_eq!(
        brief,
        stdout(&mazo(dir.path(), &["brief", "--file", "mazo.yaml"])),
        "--file after the subcommand"
    );

    let lines = brief.lines().count();
    assert!(lines <= 30, "brief has {lines} lines (budget 30)");
    assert!(brief.ends_with('\n'));
    assert!(!brief.contains('\r'));
    for line in brief.lines() {
        assert_eq!(line.trim_end(), line, "trailing whitespace in {line:?}");
        assert!(!line.contains('\u{1b}'), "ANSI escape in brief");
    }
    insta::assert_snapshot!("fixture_brief", brief);
}

#[test]
fn fixture_navigation_snapshots() {
    let dir = project_dir();

    let out = mazo(dir.path(), &["validate"]);
    assert_eq!(code(&out), 0, "{}", stderr(&out));
    assert_eq!(stderr(&out), "");
    insta::assert_snapshot!("fixture_validate", stdout(&out));

    let out = mazo(dir.path(), &["docs"]);
    assert_eq!(code(&out), 0, "{}", stderr(&out));
    insta::assert_snapshot!("fixture_docs_index", stdout(&out));

    let out = mazo(dir.path(), &["docs", "rust/errors"]);
    assert_eq!(code(&out), 0, "{}", stderr(&out));
    let topic = stdout(&out);
    assert!(topic.starts_with("# Error handling\n"));
    assert!(topic.ends_with('\n'));
    assert!(!topic.contains("Error conventions and Result usage.\n\n"));
    insta::assert_snapshot!("fixture_docs_rust_errors", topic);

    let alias = mazo(dir.path(), &["docs", "errors"]);
    assert_eq!(code(&alias), 0, "{}", stderr(&alias));
    assert_eq!(
        stdout(&alias),
        topic,
        "unique alias resolves to the same topic"
    );

    let out = mazo(dir.path(), &["show", "rust"]);
    assert_eq!(code(&out), 0, "{}", stderr(&out));
    insta::assert_snapshot!("fixture_show_rust", stdout(&out));

    let out = mazo(dir.path(), &["show", "postgres"]);
    assert_eq!(code(&out), 0, "{}", stderr(&out));
    insta::assert_snapshot!("fixture_show_postgres", stdout(&out));

    let out = mazo(dir.path(), &["list"]);
    assert_eq!(code(&out), 0, "{}", stderr(&out));
    insta::assert_snapshot!("fixture_list", stdout(&out));

    let out = mazo(dir.path(), &["list", "--installed"]);
    assert_eq!(code(&out), 0, "{}", stderr(&out));
    insta::assert_snapshot!("fixture_list_installed", stdout(&out));
}

#[test]
fn fixture_json_outputs() {
    let dir = project_dir();

    let out = mazo(dir.path(), &["list", "--json"]);
    assert_eq!(code(&out), 0, "{}", stderr(&out));
    let raw = stdout(&out);
    let value: serde_json::Value = serde_json::from_str(&raw).expect("valid JSON");
    assert_eq!(value["packs"].as_array().expect("packs array").len(), 4);
    assert_eq!(value["packs"][0]["id"], "flutter");
    assert_eq!(raw.matches('\n').count(), 1);
    insta::assert_snapshot!("fixture_list_json", raw);

    let out = mazo(dir.path(), &["show", "rust", "--json"]);
    assert_eq!(code(&out), 0, "{}", stderr(&out));
    let raw = stdout(&out);
    let value: serde_json::Value = serde_json::from_str(&raw).expect("valid JSON");
    assert_eq!(value["id"], "rust");
    assert!(
        !raw.contains("# Error handling"),
        "doc bodies must not leak"
    );
    insta::assert_snapshot!("fixture_show_rust_json", raw);

    let out = mazo(dir.path(), &["validate", "--json"]);
    assert_eq!(code(&out), 0, "{}", stderr(&out));
    let raw = stdout(&out);
    let value: serde_json::Value = serde_json::from_str(&raw).expect("valid JSON");
    assert_eq!(value["ok"], true);
    assert_eq!(value["project"], "mazo.yaml");
    assert_eq!(value["packs"], serde_json::json!(["rust", "postgres"]));
    assert_eq!(value["issues"], serde_json::json!([]));
    insta::assert_snapshot!("fixture_validate_json", raw);
}

#[test]
fn missing_project_errors() {
    let dir = tempfile::tempdir().expect("tempdir");
    for args in [
        &["brief"][..],
        &["docs"][..],
        &["validate"][..],
        &["list", "--installed"][..],
    ] {
        let out = mazo(dir.path(), args);
        assert_eq!(code(&out), 1, "{args:?}");
        assert!(stdout(&out).is_empty(), "{args:?}");
        let text = stderr(&out);
        assert!(
            text.contains("error[project-not-found]"),
            "{args:?}: {text}"
        );
        assert!(text.contains("help:"), "{args:?}: {text}");
        assert!(!text.contains("panicked"), "{args:?}: {text}");
    }
    insta::assert_snapshot!(
        "missing_project_brief",
        stderr(&mazo(dir.path(), &["brief"]))
    );
    insta::assert_snapshot!(
        "missing_project_validate",
        stderr(&mazo(dir.path(), &["validate"]))
    );
}

#[test]
fn docs_lookup_errors() {
    let dir = project_dir();

    let out = mazo(dir.path(), &["docs", "nope"]);
    assert_eq!(code(&out), 1);
    assert_eq!(stdout(&out), "");
    insta::assert_snapshot!("docs_unknown_alias", stderr(&out));

    let out = mazo(dir.path(), &["docs", "rust/nope"]);
    assert_eq!(code(&out), 1);
    assert_eq!(stdout(&out), "");
    insta::assert_snapshot!("docs_unknown_topic_in_pack", stderr(&out));

    let out = mazo(dir.path(), &["docs", "postgres/errors"]);
    assert_eq!(code(&out), 1);
    assert!(stderr(&out).contains("error[unknown-topic]"));
    assert!(stderr(&out).contains("postgres/migrations"));

    let out = mazo(dir.path(), &["docs", "flutter/testing"]);
    assert_eq!(code(&out), 1);
    insta::assert_snapshot!("docs_pack_not_selected", stderr(&out));

    let out = mazo(dir.path(), &["docs", "unknown-pack/topic"]);
    assert_eq!(code(&out), 1);
    assert!(stderr(&out).contains("error[unknown-pack]"));
    assert!(stderr(&out).contains("available packs: flutter, postgres, rust, typescript"));

    let out = mazo(dir.path(), &["show", "nope"]);
    assert_eq!(code(&out), 1);
    assert_eq!(stdout(&out), "");
    insta::assert_snapshot!("show_unknown_pack", stderr(&out));
}

#[test]
fn ambiguous_topic_alias_lists_candidates() {
    let dir = tempfile::tempdir().expect("tempdir");
    write_project(dir.path(), RUST_AND_TYPESCRIPT_WITH_OVERRIDES);
    let out = mazo(dir.path(), &["validate"]);
    assert_eq!(code(&out), 0, "{}", stderr(&out));

    let out = mazo(dir.path(), &["docs", "testing"]);
    assert_eq!(code(&out), 1);
    assert_eq!(stdout(&out), "");
    insta::assert_snapshot!("docs_ambiguous_alias", stderr(&out));

    let rust = mazo(dir.path(), &["docs", "rust/testing"]);
    assert_eq!(code(&rust), 0, "{}", stderr(&rust));
    assert!(stdout(&rust).starts_with("# Testing\n"));

    let typescript = mazo(dir.path(), &["docs", "typescript/testing"]);
    assert_eq!(code(&typescript), 0, "{}", stderr(&typescript));
    assert!(stdout(&typescript).starts_with("# Testing with Vitest\n"));
}

#[test]
fn command_conflict_between_packs_requires_override() {
    let dir = tempfile::tempdir().expect("tempdir");
    write_project(dir.path(), "version: 1\nstacks: [rust, typescript]\n");

    let out = mazo(dir.path(), &["validate"]);
    assert_eq!(code(&out), 1);
    assert_eq!(stdout(&out), "");
    insta::assert_snapshot!("validate_command_conflicts", stderr(&out));

    let out = mazo(dir.path(), &["validate", "--json"]);
    assert_eq!(code(&out), 1);
    assert_eq!(stderr(&out), "");
    let value: serde_json::Value = serde_json::from_str(&stdout(&out)).expect("valid JSON");
    assert_eq!(value["ok"], false);
    insta::assert_snapshot!("validate_command_conflicts_json", stdout(&out));

    let out = mazo(dir.path(), &["brief"]);
    assert_eq!(code(&out), 1);
    assert_eq!(stdout(&out), "");
    assert!(stderr(&out).contains("error[command-conflict]"));
}

#[test]
fn override_lookup_errors() {
    let dir = tempfile::tempdir().expect("tempdir");
    write_project(
        dir.path(),
        r"
version: 1
stacks: [rust]
overrides:
  commands:
    nope:
      run: echo nope
    build: {}
",
    );
    let out = mazo(dir.path(), &["validate"]);
    assert_eq!(code(&out), 1);
    insta::assert_snapshot!("validate_override_errors", stderr(&out));
}

#[test]
fn warnings_only_validate_exits_zero() {
    let dir = tempfile::tempdir().expect("tempdir");
    write_project(
        dir.path(),
        "version: 1\nstacks: [rust]\nvars:\n  spare: value\n",
    );

    let out = mazo(dir.path(), &["validate"]);
    assert_eq!(code(&out), 0, "{}", stderr(&out));
    assert_eq!(stdout(&out), "");
    insta::assert_snapshot!("validate_unused_var_human", stderr(&out));

    let out = mazo(dir.path(), &["validate", "--json"]);
    assert_eq!(code(&out), 0, "{}", stderr(&out));
    let value: serde_json::Value = serde_json::from_str(&stdout(&out)).expect("valid JSON");
    assert_eq!(value["ok"], true);
    insta::assert_snapshot!("validate_unused_var_json", stdout(&out));

    let out = mazo(dir.path(), &["brief"]);
    assert_eq!(
        code(&out),
        0,
        "warnings must not block brief: {}",
        stderr(&out)
    );
    assert_eq!(stderr(&out), "");
    assert!(stdout(&out).starts_with("stack: rust\n"));
}

#[test]
fn validation_codes_table() {
    struct Case {
        name: &'static str,
        yaml: &'static str,
        expected: &'static str,
        exit: i32,
    }
    let cases = [
        Case {
            name: "duplicate stack",
            yaml: "version: 1\nstacks: [rust, rust]\n",
            expected: "error[duplicate-stack]",
            exit: 1,
        },
        Case {
            name: "unknown pack",
            yaml: "version: 1\nstacks: [rustx]\n",
            expected: "error[unknown-pack]",
            exit: 1,
        },
        Case {
            name: "command collision",
            yaml: "version: 1\nstacks: [rust]\ncommands:\n  test:\n    desc: Local.\n    run: echo hi\n",
            expected: "error[command-collision]",
            exit: 1,
        },
        Case {
            name: "unknown var",
            yaml: "version: 1\nstacks: [rust]\ncommands:\n  local:\n    desc: Local.\n    run: echo {{vars.missing}}\n",
            expected: "error[unknown-var]",
            exit: 1,
        },
        Case {
            name: "bad placeholder",
            yaml: "version: 1\nstacks: [rust]\ncommands:\n  local:\n    desc: Local.\n    run: echo {{oops}}\n",
            expected: "error[bad-placeholder]",
            exit: 1,
        },
        Case {
            name: "unused var",
            yaml: "version: 1\nstacks: [rust]\nvars: {spare: x}\n",
            expected: "warning[unused-var]",
            exit: 0,
        },
        Case {
            name: "unknown top-level field",
            yaml: "version: 1\nstacks: [rust]\nextra: true\n",
            expected: "error[schema]",
            exit: 1,
        },
        Case {
            name: "unknown agent field",
            yaml: "version: 1\nstacks: [rust]\nagent:\n  budget: 100\n  nope: 1\n",
            expected: "error[schema]",
            exit: 1,
        },
        Case {
            name: "bad project version",
            yaml: "version: 2\nstacks: [rust]\n",
            expected: "error[schema]",
            exit: 1,
        },
        Case {
            name: "empty stacks",
            yaml: "version: 1\nstacks: []\n",
            expected: "error[schema]",
            exit: 1,
        },
        Case {
            name: "budget out of range",
            yaml: "version: 1\nstacks: [rust]\nagent:\n  budget: 5\n",
            expected: "error[schema]",
            exit: 1,
        },
        Case {
            name: "duplicate agent target",
            yaml: "version: 1\nstacks: [rust]\nagent:\n  targets: [claude, claude]\n",
            expected: "error[schema]",
            exit: 1,
        },
        Case {
            name: "empty targets",
            yaml: "version: 1\nstacks: [rust]\nagent:\n  targets: []\n",
            expected: "error[schema]",
            exit: 1,
        },
        Case {
            name: "invalid var name",
            yaml: "version: 1\nstacks: [rust]\nvars:\n  Bad: x\n",
            expected: "error[schema]",
            exit: 1,
        },
        Case {
            name: "empty command run",
            yaml: "version: 1\nstacks: [rust]\ncommands:\n  local:\n    desc: Local.\n    run: \"\"\n",
            expected: "error[schema]",
            exit: 1,
        },
        Case {
            name: "duplicate yaml key",
            yaml: "version: 1\nstacks: [rust]\nstacks: [flutter]\n",
            expected: "error[schema]",
            exit: 1,
        },
        Case {
            name: "yaml syntax error",
            yaml: "version: 1\nstacks: [rust\n",
            expected: "error[yaml-syntax]",
            exit: 1,
        },
    ];

    for case in cases {
        let (exit, out, err) = validate_yaml(case.yaml);
        assert_eq!(exit, case.exit, "{}: {err}", case.name);
        assert!(out.is_empty(), "{}: stdout should be empty", case.name);
        assert!(
            err.contains(case.expected),
            "{}: expected {} in {err}",
            case.name,
            case.expected
        );
        assert!(!err.contains("panicked"), "{}: {err}", case.name);
        assert!(!err.contains('\u{1b}'), "{}: ANSI in error", case.name);
    }
}

#[test]
fn error_snapshots_for_representative_issues() {
    let (_, _, err) = validate_yaml("version: 1\nstacks: [rust, rust]\n");
    insta::assert_snapshot!("validate_duplicate_stack", err);

    let (_, _, err) = validate_yaml("version: 1\nstacks: [rust]\nextra: true\n");
    insta::assert_snapshot!("validate_unknown_field", err);

    let (_, _, err) = validate_yaml(
        "version: 1\nstacks: [rust]\ncommands:\n  local:\n    desc: Local.\n    run: echo {{vars.missing}}\n",
    );
    insta::assert_snapshot!("validate_unknown_var", err);

    let (_, _, err) = validate_yaml("version: 1\nstacks: [rust]\nvars: {spare: x}\n");
    insta::assert_snapshot!("validate_unused_var_warning", err);
}

#[test]
fn validate_json_reports_parse_and_schema_errors() {
    let dir = tempfile::tempdir().expect("tempdir");
    write_project(dir.path(), "version: 1\nstacks: [rust\n");
    let out = mazo(dir.path(), &["validate", "--json"]);
    assert_eq!(code(&out), 1);
    assert_eq!(stderr(&out), "");
    let raw = stdout(&out);
    let value: serde_json::Value = serde_json::from_str(&raw).expect("valid JSON");
    assert_eq!(value["ok"], false);
    assert_eq!(value["packs"], serde_json::json!([]));
    assert_eq!(value["issues"][0]["code"], "yaml-syntax");
    assert_eq!(value["issues"][0]["file"], "mazo.yaml");
    insta::assert_snapshot!("validate_json_syntax_error", raw);

    write_project(dir.path(), "version: 1\nstacks: [rust]\nextra: true\n");
    let out = mazo(dir.path(), &["validate", "--json"]);
    assert_eq!(code(&out), 1);
    let raw = stdout(&out);
    let value: serde_json::Value = serde_json::from_str(&raw).expect("valid JSON");
    assert_eq!(value["issues"][0]["code"], "schema");
    assert_eq!(value["issues"][0]["file"], "mazo.yaml");
    insta::assert_snapshot!("validate_json_schema_error", raw);
}

#[test]
fn init_refuses_to_overwrite_without_force() {
    let dir = project_dir();
    let out = mazo(dir.path(), &["init", "--stacks", "rust"]);
    assert_eq!(code(&out), 1);
    assert_eq!(stdout(&out), "");
    insta::assert_snapshot!("init_existing_file", stderr(&out));
    assert_eq!(
        fs::read_to_string(dir.path().join("mazo.yaml")).expect("mazo.yaml"),
        FIXTURE_PROJECT,
        "existing file must be untouched"
    );

    let out = mazo(dir.path(), &["init", "--stacks", "rust", "--force"]);
    assert_eq!(code(&out), 0, "{}", stderr(&out));
    assert_eq!(
        fs::read_to_string(dir.path().join("mazo.yaml")).expect("mazo.yaml"),
        "version: 1\nstacks:\n  - rust\n"
    );
}

#[test]
fn init_validates_stack_list() {
    let dir = tempfile::tempdir().expect("tempdir");
    let cases: [(&[&str], &str); 5] = [
        (&["init", "--stacks", "rust,nope"], "error[unknown-pack]"),
        (&["init", "--stacks", "rust,rust"], "error[duplicate-stack]"),
        (&["init", "--stacks", ""], "error[schema]"),
        (&["init", "--stacks", "rust,,postgres"], "error[schema]"),
        (&["init", "--stacks", "Rust"], "error[schema]"),
    ];
    for (args, expected) in cases {
        let out = mazo(dir.path(), args);
        assert_eq!(code(&out), 1, "{args:?}");
        assert!(stdout(&out).is_empty(), "{args:?}");
        assert!(
            stderr(&out).contains(expected),
            "{args:?}: {}",
            stderr(&out)
        );
        assert!(
            !dir.path().join("mazo.yaml").exists(),
            "{args:?} must not create a file"
        );
    }
    insta::assert_snapshot!(
        "init_unknown_pack",
        stderr(&mazo(dir.path(), &["init", "--stacks", "rust,nope"]))
    );

    let out = mazo(
        dir.path(),
        &[
            "init",
            "--stacks",
            "rust,flutter",
            "--file",
            "missing/mazo.yaml",
        ],
    );
    assert_eq!(code(&out), 1);
    assert!(stderr(&out).contains("error[io]"));

    let out = mazo(
        dir.path(),
        &["init", "--stacks", "rust,flutter", "--file", "custom.yaml"],
    );
    assert_eq!(code(&out), 0, "{}", stderr(&out));
    assert!(dir.path().join("custom.yaml").exists());
    assert!(!dir.path().join("mazo.yaml").exists());
    insta::assert_snapshot!("init_custom_file", stdout(&out));
}

#[test]
fn explicit_file_flag_controls_project_selection() {
    let dir = tempfile::tempdir().expect("tempdir");
    let project = dir.path().join("proj");
    fs::create_dir_all(&project).expect("mkdir proj");
    write_project(&project, FIXTURE_PROJECT);
    write_project(dir.path(), "version: 1\nstacks: [flutter]\n");

    let before = mazo(dir.path(), &["--file", "proj/mazo.yaml", "validate"]);
    assert_eq!(code(&before), 0, "{}", stderr(&before));
    insta::assert_snapshot!("validate_explicit_file", stdout(&before));

    let after = mazo(dir.path(), &["validate", "--file", "proj/mazo.yaml"]);
    assert_eq!(stdout(&after), stdout(&before));

    let brief_explicit = mazo(dir.path(), &["brief", "--file", "proj/mazo.yaml"]);
    let brief_inside = mazo(&project, &["brief"]);
    assert_eq!(code(&brief_explicit), 0, "{}", stderr(&brief_explicit));
    assert_eq!(stdout(&brief_explicit), stdout(&brief_inside));

    let missing = mazo(dir.path(), &["brief", "--file", "nope/mazo.yaml"]);
    assert_eq!(code(&missing), 1);
    assert!(stderr(&missing).contains("error[io]"));
    assert!(stderr(&missing).contains("nope/mazo.yaml"));
}

#[test]
fn discovery_walks_up_from_subdirectories() {
    let dir = project_dir();
    let nested = dir.path().join("a/b");
    fs::create_dir_all(&nested).expect("mkdir nested");

    let root_brief = stdout(&mazo(dir.path(), &["brief"]));
    let nested_brief = mazo(&nested, &["brief"]);
    assert_eq!(code(&nested_brief), 0, "{}", stderr(&nested_brief));
    assert_eq!(stdout(&nested_brief), root_brief);

    let out = mazo(&nested, &["validate"]);
    assert_eq!(code(&out), 0, "{}", stderr(&out));
    insta::assert_snapshot!("validate_from_subdir", stdout(&out));
}

#[test]
fn usage_errors_exit_with_code_2() {
    let dir = tempfile::tempdir().expect("tempdir");
    for args in [&["bogus"][..], &["show"][..], &["init"][..]] {
        let out = mazo(dir.path(), args);
        assert_eq!(code(&out), 2, "{args:?}");
        assert!(stdout(&out).is_empty(), "{args:?}");
        assert!(
            stderr(&out).contains("Usage: mazo"),
            "{args:?}: {}",
            stderr(&out)
        );
    }

    let out = mazo(dir.path(), &["--version"]);
    assert_eq!(code(&out), 0);
    insta::assert_snapshot!("version_output", stdout(&out));

    let out = mazo(dir.path(), &["--help"]);
    assert_eq!(code(&out), 0);
    insta::assert_snapshot!("help_output", stdout(&out));
}

#[test]
fn handles_bom_and_crlf() {
    let dir = tempfile::tempdir().expect("tempdir");
    let crlf = FIXTURE_PROJECT.replace('\n', "\r\n");
    fs::write(dir.path().join("mazo.yaml"), format!("\u{feff}{crlf}")).expect("write");

    let out = mazo(dir.path(), &["validate"]);
    assert_eq!(code(&out), 0, "{}", stderr(&out));
    insta::assert_snapshot!("validate_bom_crlf", stdout(&out));

    let fixture = project_dir();
    let out = mazo(dir.path(), &["brief"]);
    assert_eq!(code(&out), 0, "{}", stderr(&out));
    assert_eq!(stdout(&out), stdout(&mazo(fixture.path(), &["brief"])));
}

#[test]
fn yaml_edge_cases_fail_cleanly() {
    let (exit, out, err) = validate_yaml("");
    assert_eq!(exit, 1);
    assert_eq!(out, "");
    insta::assert_snapshot!("yaml_edge_empty", err);

    let (exit, out, err) = validate_yaml("version: 1\nstacks: []\n");
    assert_eq!(exit, 1);
    assert_eq!(out, "");
    insta::assert_snapshot!("yaml_edge_stacks_empty", err);

    let (exit, out, err) = validate_yaml("version: 1\nstacks:\n");
    assert_eq!(exit, 1);
    assert_eq!(out, "");
    insta::assert_snapshot!("yaml_edge_stacks_null", err);

    let (exit, out, err) = validate_yaml("version: 1\n\tstacks: [rust]\n");
    assert_eq!(exit, 1);
    assert_eq!(out, "");
    insta::assert_snapshot!("yaml_edge_tab", err);
}

#[test]
fn paths_with_spaces_and_unicode_work() {
    let dir = tempfile::tempdir().expect("tempdir");
    let project = dir.path().join("próyecto con espacios");
    fs::create_dir_all(&project).expect("mkdir project");
    write_project(&project, FIXTURE_PROJECT);

    let out = mazo(&project, &["validate"]);
    assert_eq!(code(&out), 0, "{}", stderr(&out));
    assert_eq!(
        stdout(&out),
        "ok: mazo.yaml (2 packs, 10 commands, 5 topics)\n"
    );

    let out = mazo(&project, &["docs", "rust/errors"]);
    assert_eq!(code(&out), 0, "{}", stderr(&out));
    assert!(stdout(&out).starts_with("# Error handling\n"));

    let out = mazo(
        dir.path(),
        &["validate", "--file", "próyecto con espacios/mazo.yaml"],
    );
    assert_eq!(code(&out), 0, "{}", stderr(&out));
    insta::assert_snapshot!("validate_unicode_explicit", stdout(&out));
}

#[test]
fn broken_pipe_exits_cleanly() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut yaml = String::from("version: 1\nstacks: [rust]\ncommands:\n");
    for index in 0..1500 {
        yaml.push_str(&format!(
            "  cmd-{index}:\n    desc: Local command number {index}.\n    run: echo command number {index} with enough padding to make this line long\n"
        ));
    }
    write_project(dir.path(), &yaml);

    let check = mazo(dir.path(), &["validate"]);
    assert_eq!(code(&check), 0, "{}", stderr(&check));

    let script =
        r#"set -o pipefail; "$1" brief | head -n 1 >/dev/null; echo "exit=${PIPESTATUS[0]}""#;
    let out = Command::new("bash")
        .current_dir(dir.path())
        .args(["-c", script, "_", BIN])
        .output()
        .expect("spawn bash");
    assert!(out.status.success(), "bash failed: {}", stderr(&out));
    assert_eq!(stdout(&out), "exit=0\n");
    assert!(stderr(&out).is_empty(), "stderr: {}", stderr(&out));
}
