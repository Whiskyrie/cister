//! Whole flow through the library: init to archive, with approvals made by library call.

use cister::guard::{decide, Decision};
use cister::stage::{status, Detail, Stage};
use cister::{approve, archive, change, validate, verify};
use std::fs;

const BRIEF: &str =
    "## What\nAdd a login form.\n## Why\nUsers need accounts.\n## Approach\nA small form.\n";
const SPEC: &str = "## Requirement: Login\n### Scenario: valid credentials\nGiven a user, when they sign in, then they see home.\n";

const AAR: &str =
    "## Expected\nA form.\n## Actual\nA form.\n## Why\nNo gap.\n## Next\nKeep it small.\n";

fn git(root: &std::path::Path, args: &[&str]) {
    let ok = std::process::Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "-C"])
        .arg(root)
        .args(args)
        .output()
        .unwrap()
        .status
        .success();
    assert!(ok, "git {args:?}");
}

/// A change at stage 6 in a fresh git repository, verified with `true`.
fn verified_in_git() -> (tempfile::TempDir, std::path::PathBuf, std::path::PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    git(&root, &["init", "-q"]);
    fs::write(root.join("main.rs"), "fn main() {}\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "init"]);
    change::init(&root).unwrap();
    let dir = change::new_change(&root, "c").unwrap();
    fs::write(dir.join("brief.md"), BRIEF).unwrap();
    approve::approve(&dir, 1).unwrap();
    fs::write(dir.join("spec.md"), SPEC).unwrap();
    approve::approve(&dir, 2).unwrap();
    fs::write(dir.join("tasks.md"), "- [x] a\n").unwrap();
    fs::write(root.join("new.rs"), "// new\n").unwrap();
    assert_eq!(
        verify::verify(&root, &dir, &["true".to_string()], 3).unwrap(),
        0
    );
    fs::write(dir.join("aar.md"), AAR).unwrap();
    assert_eq!(status(&dir).unwrap().detail, Detail::Ready);
    (tmp, root, dir)
}

#[test]
fn verification_goes_stale_when_code_changes() {
    for edit in ["edit", "add", "delete"] {
        let (_tmp, root, dir) = verified_in_git();
        match edit {
            "edit" => fs::write(root.join("main.rs"), "fn main() { }\n").unwrap(),
            "add" => fs::write(root.join("other.rs"), "\n").unwrap(),
            _ => fs::remove_file(root.join("main.rs")).unwrap(),
        }
        let st = status(&dir).unwrap();
        assert_eq!(
            (st.stage, st.detail),
            (Stage::Verify, Detail::Stale),
            "{edit}"
        );
    }
}

#[test]
fn commit_and_writes_inside_cister_keep_the_verification() {
    let (_tmp, root, dir) = verified_in_git();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "work"]);
    fs::write(root.join("cister/lessons.md"), "x\n").unwrap();
    assert_eq!(status(&dir).unwrap().detail, Detail::Ready);
    fs::write(root.join("new.rs"), "// changed\n").unwrap();
    assert_eq!(status(&dir).unwrap().detail, Detail::Stale);
    fs::write(root.join("new.rs"), "// new\n").unwrap();
    assert_eq!(status(&dir).unwrap().detail, Detail::Ready);
}

#[test]
fn full_change_from_init_to_archive() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    change::init(&root).unwrap();
    let dir = change::new_change(&root, "add-login").unwrap();

    let st = status(&dir).unwrap();
    assert_eq!(st.stage, Stage::Explore);
    assert!(matches!(st.detail, Detail::Missing(_)));

    let source_hook = serde_json::json!({
        "tool_name": "Edit",
        "tool_input": { "file_path": root.join("src/main.rs") },
        "cwd": root,
    })
    .to_string();
    assert!(matches!(decide(&source_hook), Decision::Block(_)));

    fs::write(dir.join("brief.md"), BRIEF).unwrap();
    let st = status(&dir).unwrap();
    assert_eq!(st.stage, Stage::Explore);
    assert!(matches!(st.detail, Detail::AwaitingApproval(_)));
    assert!(matches!(decide(&source_hook), Decision::Block(_)));
    approve::approve(&dir, 1_000).unwrap();
    assert_eq!(status(&dir).unwrap().stage, Stage::Specify);

    // Editing the approved brief drops the approval.
    fs::write(dir.join("brief.md"), format!("{BRIEF}More detail.\n")).unwrap();
    assert_eq!(status(&dir).unwrap().stage, Stage::Explore);
    approve::approve(&dir, 2_000).unwrap();
    assert_eq!(status(&dir).unwrap().stage, Stage::Specify);

    fs::write(dir.join("spec.md"), SPEC).unwrap();
    approve::approve(&dir, 3_000).unwrap();
    assert_eq!(status(&dir).unwrap().stage, Stage::Plan);

    fs::write(
        dir.join("tasks.md"),
        "- [ ] write the form\n- [ ] wire the route\n",
    )
    .unwrap();
    let st = status(&dir).unwrap();
    assert_eq!(st.stage, Stage::Implement);
    assert!(matches!(st.detail, Detail::Tasks { done: 0, total: 2 }));

    let hook = serde_json::json!({
        "tool_name": "Edit",
        "tool_input": { "file_path": root.join("src/main.rs") },
        "cwd": root,
    })
    .to_string();
    assert_eq!(decide(&hook), Decision::Allow);

    fs::write(
        dir.join("tasks.md"),
        "- [x] write the form\n- [x] wire the route\n",
    )
    .unwrap();
    let st = status(&dir).unwrap();
    assert_eq!(st.stage, Stage::Verify);
    assert!(matches!(st.detail, Detail::NeedsVerify));

    let code = verify::verify(&root, &dir, &["true".to_string()], 4_000).unwrap();
    assert_eq!(code, 0);
    let st = status(&dir).unwrap();
    assert_eq!(st.stage, Stage::Archive);
    assert_eq!(st.detail, Detail::Missing("aar.md"));
    assert!(archive::archive(&root, "add-login", 1_796_515_200).is_err());
    fs::write(dir.join("aar.md"), AAR).unwrap();
    assert_eq!(status(&dir).unwrap().detail, Detail::Ready);

    assert_eq!(validate::validate(&root).unwrap(), Vec::<String>::new());

    archive::archive(&root, "add-login", 1_796_515_200).unwrap();
    assert!(root
        .join("cister/changes/archive/2026-12-06-add-login")
        .is_dir());
    assert!(root.join("cister/specs/add-login.md").is_file());
    assert!(!dir.exists());
    assert_eq!(validate::validate(&root).unwrap(), Vec::<String>::new());
}

#[test]
fn fingerprint_handles_many_untracked_files() {
    // Thousands of paths overflow the pipe buffers; writing stdin and reading stdout in
    // sequence would hang here.
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    git(&root, &["init", "-q"]);
    fs::create_dir(root.join("many")).unwrap();
    for i in 0..5000 {
        fs::write(
            root.join(format!("many/file-with-a-long-name-{i:05}.txt")),
            "x",
        )
        .unwrap();
    }
    assert!(verify::fingerprint(&root).is_some());
}
