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
