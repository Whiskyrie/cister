//! `cister guard`: PreToolUse hook logic that blocks code edits before Implement.
//! Every doubt resolves to `Allow`, so a broken guard never blocks all edits.

use crate::root::{find_root, DIR};
use crate::stage::{status, Stage};
use std::path::{Path, PathBuf};

#[derive(Debug, PartialEq, Eq)]
pub enum Decision {
    Allow,
    Block(String),
}

/// Canonicalizes the nearest existing ancestor of `path` and re-appends the missing tail.
/// Also returns the canonical existing folder to start the root search from.
fn resolve(path: &Path) -> Option<(PathBuf, PathBuf)> {
    let mut tail = Vec::new();
    let mut existing = path;
    while !existing.exists() {
        tail.push(existing.file_name()?);
        existing = existing.parent()?;
    }
    let base = existing.canonicalize().ok()?;
    let start = if base.is_dir() {
        base.clone()
    } else {
        base.parent()?.to_path_buf()
    };
    let mut target = base;
    target.extend(tail.iter().rev());
    Some((target, start))
}

/// Decides whether the edit described by the hook JSON may proceed.
/// Never panics; any doubt is `Allow`.
pub fn decide(hook_json: &str) -> Decision {
    try_decide(hook_json).unwrap_or(Decision::Allow)
}

fn try_decide(hook_json: &str) -> Option<Decision> {
    let input: serde_json::Value = serde_json::from_str(hook_json).ok()?;
    let file = input.get("tool_input")?.get("file_path")?.as_str()?;
    let mut path = PathBuf::from(file);
    if path.is_relative() {
        path = Path::new(input.get("cwd")?.as_str()?).join(path);
        if path.is_relative() {
            return None;
        }
    }
    let (target, start) = resolve(&path)?;
    let root = find_root(&start)?.canonicalize().ok()?;
    if target.starts_with(root.join(DIR)) {
        return None;
    }
    let names = crate::change::open_changes(&root).ok()?;
    let first = names.first()?;
    let mut first_status = None;
    for name in &names {
        let dir = root.join(DIR).join("changes").join(name);
        let st = status(&dir).ok()?;
        if matches!(st.stage, Stage::Implement | Stage::Verify) {
            return None;
        }
        if name == first {
            first_status = Some(st);
        }
    }
    let st = first_status?;
    Some(Decision::Block(format!(
        "cister: {first} is at stage {}; run `cister next` before editing code",
        st.stage.id()
    )))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::fs;
    use std::path::Path;

    fn hook(path: &Path) -> String {
        json!({"tool_name": "Edit", "tool_input": {"file_path": path}}).to_string()
    }

    fn project_with_change() -> tempfile::TempDir {
        let tmp = tempfile::tempdir().unwrap();
        crate::change::init(tmp.path()).unwrap();
        crate::change::new_change(tmp.path(), "add-login").unwrap();
        fs::create_dir_all(tmp.path().join("src")).unwrap();
        tmp
    }

    #[test]
    fn allows_malformed_json() {
        assert_eq!(decide("not json {"), Decision::Allow);
    }

    #[test]
    fn allows_input_without_file_path() {
        let j = json!({"tool_name": "Edit", "tool_input": {"command": "x"}}).to_string();
        assert_eq!(decide(&j), Decision::Allow);
    }

    #[test]
    fn allows_file_outside_any_project() {
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(decide(&hook(&tmp.path().join("a.rs"))), Decision::Allow);
    }

    #[test]
    fn allows_file_inside_cister_dir() {
        let tmp = project_with_change();
        let f = tmp.path().join("cister/changes/add-login/brief.md");
        assert_eq!(decide(&hook(&f)), Decision::Allow);
    }

    #[test]
    fn allows_when_no_open_change() {
        let tmp = tempfile::tempdir().unwrap();
        crate::change::init(tmp.path()).unwrap();
        assert_eq!(decide(&hook(&tmp.path().join("main.rs"))), Decision::Allow);
    }

    #[test]
    fn blocks_source_edit_while_change_is_at_explore() {
        let tmp = project_with_change();
        match decide(&hook(&tmp.path().join("src/main.rs"))) {
            Decision::Block(msg) => {
                assert!(msg.contains("add-login"), "{msg}");
                assert!(msg.contains("explore"), "{msg}");
            }
            other => panic!("expected block, got {other:?}"),
        }
    }

    #[test]
    fn allows_source_edit_while_change_is_at_implement() {
        let tmp = project_with_change();
        let dir = tmp.path().join("cister/changes/add-login");
        let write = |name: &str, text: &str| fs::write(dir.join(name), text).unwrap();
        write("brief.md", "## What\nx\n## Why\ny\n## Approach\nz\n");
        write("spec.md", "## Requirement: A\n### Scenario: s\n");
        write("tasks.md", "- [ ] a\n");
        let mut state = crate::state::State::load(&dir).unwrap();
        for (key, file) in [("brief", "brief.md"), ("spec", "spec.md")] {
            let bytes = fs::read(dir.join(file)).unwrap();
            state.approvals.insert(
                key.to_string(),
                crate::state::Approval {
                    sha256: crate::state::sha256_hex(&bytes),
                    at: 1,
                },
            );
        }
        state.save(&dir).unwrap();
        assert_eq!(
            decide(&hook(&tmp.path().join("src/main.rs"))),
            Decision::Allow
        );
    }

    #[test]
    fn allows_new_file_in_missing_subdir() {
        // The folder does not exist yet: the guard must still resolve the project
        // and apply the stage rules (here: change at explore, so it blocks).
        let tmp = project_with_change();
        let f = tmp.path().join("src/new/file.rs");
        assert!(matches!(decide(&hook(&f)), Decision::Block(_)));
        // With a change at implement the same path is allowed (covered above).
    }

    #[test]
    fn allows_when_state_is_corrupt() {
        let tmp = project_with_change();
        fs::write(
            tmp.path().join("cister/changes/add-login/state.toml"),
            "not toml [",
        )
        .unwrap();
        assert_eq!(
            decide(&hook(&tmp.path().join("src/main.rs"))),
            Decision::Allow
        );
    }
}
