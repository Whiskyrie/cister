//! Whole flow through the library: init to archive, with approvals made by library call.

use cister::guard::{decide, Decision};
use cister::stage::{status, Detail, Stage};
use cister::{approve, archive, change, validate, verify};
use std::fs;

const BRIEF: &str =
    "## What\nAdd a login form.\n## Why\nUsers need accounts.\n## Approach\nA small form.\n";
const SPEC: &str = "## Requirement: Login\n### Scenario: valid credentials\nGiven a user, when they sign in, then they see home.\n";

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
    assert_eq!(status(&dir).unwrap().stage, Stage::Archive);

    assert_eq!(validate::validate(&root).unwrap(), Vec::<String>::new());

    archive::archive(&root, "add-login", 1_796_515_200).unwrap();
    assert!(root
        .join("cister/changes/archive/2026-12-06-add-login")
        .is_dir());
    assert!(root.join("cister/specs/add-login.md").is_file());
    assert!(!dir.exists());
    assert_eq!(validate::validate(&root).unwrap(), Vec::<String>::new());
}
