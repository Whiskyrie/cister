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
