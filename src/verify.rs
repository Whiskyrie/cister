//! `cister verify`: runs the project's test command and records the evidence.

use crate::stage::{status, Stage};
use crate::state::{State, Verification};
use crate::{Error, Result};
use std::path::Path;

/// Runs `command` in `root`, writes verify.md and the `[verification]` record, and
/// returns the command's exit code (-1 when it was killed by a signal).
pub fn verify(root: &Path, change_dir: &Path, command: &[String], now: u64) -> Result<i32> {
    let st = status(change_dir)?;
    if st.stage < Stage::Verify {
        return Err(Error::msg(format!(
            "cannot verify at stage {}; finish the earlier stages first",
            st.stage.id()
        )));
    }
    let Some((program, args)) = command.split_first() else {
        return Err(Error::msg("no command given to verify"));
    };
    let joined = command.join(" ");
    let output = std::process::Command::new(program)
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|e| Error::msg(format!("cannot run `{joined}`: {e}")))?;
    let code = output.status.code().unwrap_or(-1);

    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    if !text.ends_with('\n') {
        text.push('\n');
    }
    let md =
        format!("# Verification\n\nCommand: `{joined}`\nExit code: {code}\n\n```text\n{text}```\n");
    let path = change_dir.join("verify.md");
    std::fs::write(&path, md).map_err(|e| Error::at(&path, e))?;

    let mut state = State::load(change_dir)?;
    state.verification = Some(Verification {
        command: joined,
        exit_code: code,
        at: now,
    });
    state.save(change_dir)?;
    Ok(code)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stage::{status, Stage};
    use crate::state::{sha256_hex, Approval, State};
    use std::fs;
    use std::path::Path;
    use tempfile::tempdir;

    const BRIEF: &str = "## What\nx\n## Why\ny\n## Approach\nz\n";
    const SPEC: &str = "## Requirement: A\n### Scenario: s\n";

    /// Writes an approved brief and spec plus tasks.md; returns nothing, stage is Verify
    /// when `tasks` is fully checked.
    fn prepare(dir: &Path, tasks: &str) {
        fs::write(dir.join("brief.md"), BRIEF).unwrap();
        fs::write(dir.join("spec.md"), SPEC).unwrap();
        fs::write(dir.join("tasks.md"), tasks).unwrap();
        let mut state = State::default();
        for (key, text) in [("brief", BRIEF), ("spec", SPEC)] {
            state.approvals.insert(
                key.into(),
                Approval {
                    sha256: sha256_hex(text.as_bytes()),
                    at: 1,
                },
            );
        }
        state.save(dir).unwrap();
    }

    fn cmd(parts: &[&str]) -> Vec<String> {
        parts.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn verify_success_records_and_moves_to_archive() {
        let d = tempdir().unwrap();
        prepare(d.path(), "- [x] a\n");
        assert_eq!(status(d.path()).unwrap().stage, Stage::Verify);
        assert_eq!(verify(d.path(), d.path(), &cmd(&["true"]), 5).unwrap(), 0);
        assert_eq!(status(d.path()).unwrap().stage, Stage::Archive);
        let state = State::load(d.path()).unwrap();
        assert_eq!(state.approvals.len(), 2);
        assert_eq!(state.verification.unwrap().at, 5);
        // Re-running at Archive is allowed.
        assert_eq!(verify(d.path(), d.path(), &cmd(&["true"]), 6).unwrap(), 0);
    }

    #[test]
    fn verify_failure_records_exit_code_and_stays() {
        let d = tempdir().unwrap();
        prepare(d.path(), "- [x] a\n");
        assert_eq!(verify(d.path(), d.path(), &cmd(&["false"]), 5).unwrap(), 1);
        assert_eq!(status(d.path()).unwrap().stage, Stage::Verify);
        let v = State::load(d.path()).unwrap().verification.unwrap();
        assert_eq!(v.exit_code, 1);
        assert_eq!(v.command, "false");
        assert!(d.path().join("verify.md").exists());
    }

    #[test]
    fn verify_before_tasks_done_errors() {
        let d = tempdir().unwrap();
        prepare(d.path(), "- [ ] a\n");
        let err = verify(d.path(), d.path(), &cmd(&["true"]), 5).unwrap_err();
        assert!(err.to_string().contains("implement"), "{err}");
        assert!(!d.path().join("verify.md").exists());
        assert!(State::load(d.path()).unwrap().verification.is_none());
    }

    #[test]
    fn verify_unknown_command_errors_and_writes_nothing() {
        let d = tempdir().unwrap();
        prepare(d.path(), "- [x] a\n");
        let err = verify(d.path(), d.path(), &cmd(&["cister-no-such-cmd"]), 5).unwrap_err();
        assert!(err.to_string().contains("cister-no-such-cmd"), "{err}");
        assert!(!d.path().join("verify.md").exists());
        assert!(State::load(d.path()).unwrap().verification.is_none());
    }

    #[test]
    fn verify_empty_command_errors() {
        let d = tempdir().unwrap();
        prepare(d.path(), "- [x] a\n");
        assert!(verify(d.path(), d.path(), &[], 5).is_err());
    }

    #[test]
    fn verify_md_contains_command_and_output() {
        let d = tempdir().unwrap();
        prepare(d.path(), "- [x] a\n");
        let c = cmd(&["sh", "-c", "echo hello"]);
        assert_eq!(verify(d.path(), d.path(), &c, 5).unwrap(), 0);
        let md = fs::read_to_string(d.path().join("verify.md")).unwrap();
        assert!(md.contains("hello"), "{md}");
        assert!(md.contains("Command: `sh -c echo hello`"), "{md}");
        assert!(md.contains("Exit code: 0"), "{md}");
    }
}
