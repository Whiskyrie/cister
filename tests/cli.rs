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
fn approve_refuses_without_a_terminal() {
    let tmp = tempfile::tempdir().unwrap();
    assert!(cister(tmp.path(), &["init"]).status.success());
    assert!(cister(tmp.path(), &["new", "add-login"]).status.success());
    let change = tmp.path().join("cister/changes/add-login");
    std::fs::write(
        change.join("brief.md"),
        "## What\nx\n## Why\ny\n## Approach\nz\n",
    )
    .unwrap();
    // Sanity: the brief is valid, so only the terminal check can refuse.
    let next = cister(tmp.path(), &["next"]);
    assert!(String::from_utf8_lossy(&next.stdout).contains("approve"));
    let out = Command::new(env!("CARGO_BIN_EXE_cister"))
        .args(["approve"])
        .current_dir(tmp.path())
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stderr).contains("terminal"));
    assert!(!change.join("state.toml").exists());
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
