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
    // Symlinks pointing out of the project resolve to their target, so they count as
    // outside edits (fail-open).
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
    // Claude Code sends `file_path`; Hermes `write_file` and `patch` send `path`.
    let tool_input = input.get("tool_input")?;
    let file = tool_input
        .get("file_path")
        .or_else(|| tool_input.get("path"))?
        .as_str()?;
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
        if matches!(st.stage, Stage::Implement | Stage::Verify | Stage::Archive) {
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
    fn blocks_hermes_write_file_payload() {
        let tmp = project_with_change();
        let j = json!({
            "tool_name": "write_file",
            "tool_input": {"path": "src/main.rs"},
            "cwd": tmp.path(),
        })
        .to_string();
        assert!(matches!(decide(&j), Decision::Block(_)));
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
    fn blocks_file_under_a_source_folder_named_cister() {
        let tmp = project_with_change();
        let module = tmp.path().join("src/cister");
        fs::create_dir_all(&module).unwrap();
        assert!(matches!(
            decide(&hook(&module.join("lib.rs"))),
            Decision::Block(_)
        ));
    }

    /// Writes approved brief and spec plus the given tasks.md into a change folder.
    fn advance(tmp: &tempfile::TempDir, name: &str, tasks: &str) {
        let dir = tmp.path().join("cister/changes").join(name);
        let write = |file: &str, text: &str| fs::write(dir.join(file), text).unwrap();
        write("brief.md", "## What\nx\n## Why\ny\n## Approach\nz\n");
        write("spec.md", "## Requirement: A\n### Scenario: s\n");
        write("tasks.md", tasks);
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
    }

    #[test]
    fn allows_source_edit_while_change_is_at_implement() {
        let tmp = project_with_change();
        advance(&tmp, "add-login", "- [ ] a\n");
        assert_eq!(
            decide(&hook(&tmp.path().join("src/main.rs"))),
            Decision::Allow
        );
    }

    #[test]
    fn allows_source_edit_while_change_is_at_verify() {
        let tmp = project_with_change();
        advance(&tmp, "add-login", "- [x] a\n");
        assert_eq!(
            decide(&hook(&tmp.path().join("src/main.rs"))),
            Decision::Allow
        );
    }

    #[test]
    fn allows_source_edit_while_change_is_at_archive() {
        let tmp = project_with_change();
        advance(&tmp, "add-login", "- [x] a\n");
        let dir = tmp.path().join("cister/changes/add-login");
        fs::write(dir.join("verify.md"), "# Verification\n").unwrap();
        let mut state = crate::state::State::load(&dir).unwrap();
        state.verification = Some(crate::state::Verification {
            command: "true".to_string(),
            exit_code: 0,
            at: 1,
            fingerprint: None,
        });
        state.save(&dir).unwrap();
        assert_eq!(status(&dir).unwrap().stage, Stage::Archive);
        assert_eq!(
            decide(&hook(&tmp.path().join("src/main.rs"))),
            Decision::Allow
        );
    }

    #[test]
    fn allows_when_any_open_change_is_at_implement() {
        let tmp = project_with_change();
        crate::change::new_change(tmp.path(), "zeta").unwrap();
        advance(&tmp, "zeta", "- [ ] a\n");
        assert_eq!(
            decide(&hook(&tmp.path().join("src/main.rs"))),
            Decision::Allow
        );
    }

    #[test]
    fn blocks_new_file_in_missing_subdir_at_explore() {
        // The folder does not exist yet; the path must still resolve into the project.
        let tmp = project_with_change();
        let f = tmp.path().join("src/new/file.rs");
        assert!(matches!(decide(&hook(&f)), Decision::Block(_)));
    }

    #[test]
    fn allows_new_file_in_missing_subdir() {
        let tmp = project_with_change();
        advance(&tmp, "add-login", "- [ ] a\n");
        let f = tmp.path().join("src/new/file.rs");
        assert_eq!(decide(&hook(&f)), Decision::Allow);
    }

    #[test]
    fn blocks_relative_path_joined_to_cwd() {
        let tmp = project_with_change();
        let j = json!({"tool_input": {"file_path": "src/main.rs"}, "cwd": tmp.path()}).to_string();
        assert!(matches!(decide(&j), Decision::Block(_)));
    }

    #[test]
    fn allows_relative_path_without_cwd() {
        let j = json!({"tool_input": {"file_path": "src/main.rs"}}).to_string();
        assert_eq!(decide(&j), Decision::Allow);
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
