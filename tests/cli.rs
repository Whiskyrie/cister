use std::process::Command;

fn cister(dir: &std::path::Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_cister"))
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap()
}

#[test]
fn init_then_new_creates_change_dir() {
    let tmp = tempfile::tempdir().unwrap();
    assert!(cister(tmp.path(), &["init"]).status.success());
    let out = cister(tmp.path(), &["new", "add-login"]);
    assert!(out.status.success(), "{out:?}");
    assert!(tmp.path().join("cister/changes/add-login").is_dir());
}

#[test]
fn new_outside_project_exits_1_with_hint() {
    let tmp = tempfile::tempdir().unwrap();
    let out = cister(tmp.path(), &["new", "x"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("cister init"));
}

#[test]
fn next_after_new_reports_stage_1_missing_brief() {
    let tmp = tempfile::tempdir().unwrap();
    assert!(cister(tmp.path(), &["init"]).status.success());
    assert!(cister(tmp.path(), &["new", "add-login"]).status.success());
    let out = cister(tmp.path(), &["next"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("stage 1 of 6: explore"), "{s}");
    assert!(s.contains("Missing: brief.md"), "{s}");
}

#[test]
fn approve_works_without_a_terminal() {
    let tmp = tempfile::tempdir().unwrap();
    assert!(cister(tmp.path(), &["init"]).status.success());
    assert!(cister(tmp.path(), &["new", "add-login"]).status.success());
    let change = tmp.path().join("cister/changes/add-login");
    std::fs::write(
        change.join("brief.md"),
        "## What\nx\n## Why\ny\n## Approach\nz\n",
    )
    .unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_cister"))
        .args(["approve"])
        .current_dir(tmp.path())
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "approved brief.md\n");
    assert!(change.join("state.toml").exists());
    let next = cister(tmp.path(), &["next"]);
    assert!(String::from_utf8_lossy(&next.stdout).contains("stage 2 of 6: specify"));
}

#[test]
fn verify_runs_command_and_exits_with_its_code() {
    use cister::state::{sha256_hex, Approval, State};
    let tmp = tempfile::tempdir().unwrap();
    assert!(cister(tmp.path(), &["init"]).status.success());
    assert!(cister(tmp.path(), &["new", "add-login"]).status.success());
    let change = tmp.path().join("cister/changes/add-login");
    let brief = "## What\nx\n## Why\ny\n## Approach\nz\n";
    let spec = "## Requirement: A\n### Scenario: s\n";
    std::fs::write(change.join("brief.md"), brief).unwrap();
    std::fs::write(change.join("spec.md"), spec).unwrap();
    std::fs::write(change.join("tasks.md"), "- [x] a\n").unwrap();
    let mut state = State::default();
    for (key, text) in [("brief", brief), ("spec", spec)] {
        state.approvals.insert(
            key.into(),
            Approval {
                sha256: sha256_hex(text.as_bytes()),
                at: 1,
            },
        );
    }
    state.save(&change).unwrap();
    let out = cister(tmp.path(), &["verify", "--", "true"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(change.join("verify.md").exists());
    let out = cister(tmp.path(), &["verify", "--", "false"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
}

#[test]
fn guard_blocks_with_exit_2_and_reason_on_stderr() {
    use std::io::Write;
    use std::process::Stdio;
    let tmp = tempfile::tempdir().unwrap();
    assert!(cister(tmp.path(), &["init"]).status.success());
    assert!(cister(tmp.path(), &["new", "add-login"]).status.success());
    let hook = serde_json::json!({
        "tool_name": "Edit",
        "tool_input": {"file_path": tmp.path().join("src/main.rs")},
    })
    .to_string();
    let mut child = Command::new(env!("CARGO_BIN_EXE_cister"))
        .arg("guard")
        .current_dir(tmp.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(hook.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("add-login") && err.contains("explore"),
        "{err}"
    );
    assert!(out.stdout.is_empty());
}

#[test]
fn guard_with_empty_stdin_exits_0_silently() {
    use std::process::Stdio;
    let tmp = tempfile::tempdir().unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_cister"))
        .arg("guard")
        .current_dir(tmp.path())
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stderr.is_empty() && out.stdout.is_empty());
}

#[test]
fn init_with_unknown_harness_exits_1_and_creates_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let out = cister(tmp.path(), &["init", "--harness", "claude,bogus"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("unknown harness \"bogus\""), "{err}");
    assert!(err.contains("claude, hermes"), "{err}");
    assert!(!tmp.path().join("cister").exists());
    assert!(!tmp.path().join(".claude").exists());
}

fn init_with_change(tmp: &std::path::Path) -> std::path::PathBuf {
    assert!(cister(tmp, &["init"]).status.success());
    assert!(cister(tmp, &["new", "add-login"]).status.success());
    tmp.join("cister/changes/add-login")
}

/// Writes an approved brief and spec plus fully checked tasks, so the change is at verify.
fn prepare_for_verify(change: &std::path::Path) {
    use cister::state::{sha256_hex, Approval, State};
    let brief = "## What\nx\n## Why\ny\n## Approach\nz\n";
    let spec = "## Requirement: A\n### Scenario: s\n";
    std::fs::write(change.join("brief.md"), brief).unwrap();
    std::fs::write(change.join("spec.md"), spec).unwrap();
    std::fs::write(change.join("tasks.md"), "- [x] a\n").unwrap();
    let mut state = State::default();
    for (key, text) in [("brief", brief), ("spec", spec)] {
        state.approvals.insert(
            key.into(),
            Approval {
                sha256: sha256_hex(text.as_bytes()),
                at: 1,
            },
        );
    }
    state.save(change).unwrap();
}

#[test]
fn next_with_no_open_change_says_so_and_exits_0() {
    let tmp = tempfile::tempdir().unwrap();
    assert!(cister(tmp.path(), &["init"]).status.success());
    let out = cister(tmp.path(), &["next"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(
        s.contains("No open change. Start one with `cister new <name>`."),
        "{s}"
    );
}

#[test]
fn next_with_several_open_changes_lists_them_and_exits_0() {
    let tmp = tempfile::tempdir().unwrap();
    assert!(cister(tmp.path(), &["init"]).status.success());
    assert!(cister(tmp.path(), &["new", "a"]).status.success());
    assert!(cister(tmp.path(), &["new", "b"]).status.success());
    let out = cister(tmp.path(), &["next"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(
        s.contains("Open changes: a, b. Run `cister next <name>`."),
        "{s}"
    );
}

#[test]
fn next_with_unknown_name_still_exits_1() {
    let tmp = tempfile::tempdir().unwrap();
    assert!(cister(tmp.path(), &["init"]).status.success());
    let out = cister(tmp.path(), &["next", "ghost"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
}

#[test]
fn usage_error_exits_1_not_2() {
    let tmp = tempfile::tempdir().unwrap();
    let out = cister(tmp.path(), &["bogus"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(!out.stderr.is_empty());
}

#[test]
fn help_exits_0() {
    let tmp = tempfile::tempdir().unwrap();
    let out = cister(tmp.path(), &["--help"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("Usage"));
}

#[test]
fn verify_failure_prints_the_captured_output_to_stderr() {
    let tmp = tempfile::tempdir().unwrap();
    let change = init_with_change(tmp.path());
    prepare_for_verify(&change);
    let out = cister(
        tmp.path(),
        &["verify", "--", "sh", "-c", "echo boom; exit 3"],
    );
    assert_eq!(out.status.code(), Some(3), "{out:?}");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("boom"), "{err}");
}

#[test]
fn verify_success_prints_only_the_summary_line() {
    let tmp = tempfile::tempdir().unwrap();
    let change = init_with_change(tmp.path());
    prepare_for_verify(&change);
    let out = cister(tmp.path(), &["verify", "--", "sh", "-c", "echo boom"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(!String::from_utf8_lossy(&out.stderr).contains("boom"));
}

#[test]
fn validate_prints_ok_on_a_clean_project() {
    let tmp = tempfile::tempdir().unwrap();
    init_with_change(tmp.path());
    let out = cister(tmp.path(), &["validate"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "ok");
}

#[test]
fn validate_exits_1_when_spec_exists_before_brief_approval() {
    let tmp = tempfile::tempdir().unwrap();
    let change = init_with_change(tmp.path());
    std::fs::write(
        change.join("brief.md"),
        "## What\nx\n## Why\ny\n## Approach\nz\n",
    )
    .unwrap();
    std::fs::write(
        change.join("spec.md"),
        "## Requirement: A\n### Scenario: s\n",
    )
    .unwrap();
    let out = cister(tmp.path(), &["validate"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("add-login") && err.contains("spec.md"),
        "{err}"
    );
}

#[test]
fn archive_exits_1_before_the_archive_stage() {
    let tmp = tempfile::tempdir().unwrap();
    init_with_change(tmp.path());
    let out = cister(tmp.path(), &["archive"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(tmp.path().join("cister/changes/add-login").is_dir());
}

#[test]
fn archive_exits_0_on_a_prepared_change() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let change = init_with_change(&root);
    prepare_for_verify(&change);
    cister::verify::verify(&root, &change, &["true".to_string()], 2).unwrap();
    let out = cister(&root, &["archive"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("aar.md"),
        "{out:?}"
    );
    std::fs::write(
        change.join("aar.md"),
        "## Expected\na\n## Actual\nb\n## Why\nc\n## Next\nd\n",
    )
    .unwrap();
    let out = cister(&root, &["archive"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(root.join("cister/lessons.md").is_file());
    assert!(root.join("cister/specs/add-login.md").is_file());
    assert!(!change.exists());
}

#[test]
fn verify_without_command_uses_config() {
    let tmp = tempfile::tempdir().unwrap();
    let change = init_with_change(tmp.path());
    prepare_for_verify(&change);
    std::fs::write(
        tmp.path().join("cister/config.toml"),
        "test_command = [\"sh\", \"-c\", \"echo from-config\"]\n",
    )
    .unwrap();
    let out = cister(tmp.path(), &["verify"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let md = std::fs::read_to_string(change.join("verify.md")).unwrap();
    assert!(md.contains("from-config"), "{md}");
}

#[test]
fn verify_explicit_command_wins_over_config() {
    let tmp = tempfile::tempdir().unwrap();
    let change = init_with_change(tmp.path());
    prepare_for_verify(&change);
    std::fs::write(
        tmp.path().join("cister/config.toml"),
        "test_command = [\"false\"]\n",
    )
    .unwrap();
    let out = cister(tmp.path(), &["verify", "--", "true"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let md = std::fs::read_to_string(change.join("verify.md")).unwrap();
    assert!(md.contains("Command: `true`"), "{md}");
}

#[test]
fn verify_without_command_or_config_exits_1_and_writes_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let change = init_with_change(tmp.path());
    prepare_for_verify(&change);
    let out = cister(tmp.path(), &["verify"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("-- <command>") && err.contains("test_command"),
        "{err}"
    );
    assert!(!change.join("verify.md").exists());
}

#[test]
fn verify_with_invalid_config_exits_1_naming_config() {
    let tmp = tempfile::tempdir().unwrap();
    let change = init_with_change(tmp.path());
    prepare_for_verify(&change);
    std::fs::write(tmp.path().join("cister/config.toml"), "test_command = [\n").unwrap();
    let out = cister(tmp.path(), &["verify"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stderr).contains("config.toml"));
    assert!(!change.join("verify.md").exists());
}

#[test]
fn list_exits_0() {
    let tmp = tempfile::tempdir().unwrap();
    init_with_change(tmp.path());
    let out = cister(tmp.path(), &["list"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "open:\n  add-login  stage 1 of 6: explore\n"
    );
}

#[test]
fn help_lists_commands_without_guard() {
    let tmp = tempfile::tempdir().unwrap();
    let out = cister(tmp.path(), &["--help"]);
    let help = String::from_utf8_lossy(&out.stdout);
    for cmd in [
        "init", "new", "next", "approve", "verify", "archive", "validate", "list",
    ] {
        assert!(
            help.contains(&format!("  {cmd} ")),
            "{cmd} missing:\n{help}"
        );
    }
    assert!(!help.contains("  guard "), "{help}");
}

fn cister_no_tty(dir: &std::path::Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_cister"))
        .args(args)
        .current_dir(dir)
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap()
}

#[test]
fn spec_wizard_needs_a_terminal() {
    let tmp = tempfile::tempdir().unwrap();
    let change = init_with_change(tmp.path());
    let out = cister_no_tty(tmp.path(), &["spec"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stderr)
        .contains("error: spec is interactive and needs a terminal; write the file directly"));
    assert!(!change.join("spec.md").exists());
}

#[test]
fn brief_wizard_needs_a_terminal() {
    let tmp = tempfile::tempdir().unwrap();
    let change = init_with_change(tmp.path());
    let out = cister_no_tty(tmp.path(), &["brief"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stderr)
        .contains("error: brief is interactive and needs a terminal; write the file directly"));
    assert!(!change.join("brief.md").exists());
}

#[test]
fn new_without_name_and_terminal_exits_1() {
    let tmp = tempfile::tempdir().unwrap();
    assert!(cister(tmp.path(), &["init"]).status.success());
    let out = cister_no_tty(tmp.path(), &["new"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stderr)
        .contains("error: a change name is required (cister new <name>)"));
}
