//! `cister verify`: runs the project's test command and records the evidence.

use crate::root::DIR;
use crate::stage::{status, Stage};
use crate::state::{State, Verification};
use crate::{Error, Result};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

/// Runs git in `root` and returns its stdout split on NUL; `None` when git fails.
fn git(root: &Path, args: &[&str]) -> Option<Vec<String>> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    out.status.success().then(|| {
        String::from_utf8_lossy(&out.stdout)
            .split('\0')
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect()
    })
}

/// SHA-256 over (path, blob id) of every tracked or untracked, not ignored, file under `root`
/// outside `cister/`, as it is on disk. Same content gives the same value before and after a
/// commit. `None` outside a git repository or when git fails.
pub fn fingerprint(root: &Path) -> Option<String> {
    let exclude = format!(":(exclude){DIR}");
    let mut files = BTreeMap::new();
    for entry in git(root, &["ls-files", "-s", "-z", "--", ".", &exclude])? {
        let (meta, path) = entry.split_once('\t')?;
        files.insert(path.to_string(), meta.split(' ').nth(1)?.to_string());
    }
    let changed = git(
        root,
        &[
            "ls-files",
            "-m",
            "-o",
            "-d",
            "--exclude-standard",
            "-z",
            "--",
            ".",
            &exclude,
        ],
    )?;
    let mut to_hash = Vec::new();
    for path in changed {
        let full = root.join(&path);
        if full.is_file() {
            to_hash.push(path);
        } else if !full.exists() {
            files.remove(&path);
        } // a directory here is a submodule: keep the recorded commit id
    }
    to_hash.sort();
    to_hash.dedup();
    if !to_hash.is_empty() {
        // shortcut: paths with a newline cannot go through --stdin-paths; such a repo gets no
        // fingerprint (`None`), which a recorded one treats as stale.
        if to_hash.iter().any(|p| p.contains('\n')) {
            return None;
        }
        let mut child = Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["hash-object", "--stdin-paths"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let mut input = to_hash.join("\n");
        input.push('\n');
        // Write from a thread: with many paths git fills stdout before stdin is done.
        let mut stdin = child.stdin.take()?;
        let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()));
        let out = child.wait_with_output().ok()?;
        writer.join().ok()?.ok()?;
        if !out.status.success() {
            return None;
        }
        let ids: Vec<String> = String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(str::to_string)
            .collect();
        if ids.len() != to_hash.len() {
            return None;
        }
        files.extend(to_hash.into_iter().zip(ids));
    }
    let mut text = String::new();
    for (path, id) in &files {
        text.push_str(&format!("{path}\0{id}\n"));
    }
    Some(crate::state::sha256_hex(text.as_bytes()))
}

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
    let child = std::process::Command::new(program)
        .args(args)
        .current_dir(root)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| Error::msg(format!("cannot run `{joined}`: {e}")))?;

    // Fail closed: drop the previous record before the command's result is known, so a failed
    // write later can never leave an older passing record next to newer evidence.
    let mut state = State::load(change_dir)?;
    state.verification = None;
    if let Err(e) = state.save(change_dir) {
        let mut child = child;
        let _ = child.kill();
        let _ = child.wait();
        return Err(e);
    }
    let output = child
        .wait_with_output()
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

    state.verification = Some(Verification {
        command: joined,
        exit_code: code,
        at: now,
        fingerprint: fingerprint(root),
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

    #[test]
    fn failing_run_after_a_passing_one_records_the_failure() {
        let d = tempdir().unwrap();
        prepare(d.path(), "- [x] a\n");
        assert_eq!(verify(d.path(), d.path(), &cmd(&["true"]), 5).unwrap(), 0);
        let c = cmd(&["sh", "-c", "exit 3"]);
        assert_eq!(verify(d.path(), d.path(), &c, 6).unwrap(), 3);
        let v = State::load(d.path()).unwrap().verification.unwrap();
        assert_eq!(v.exit_code, 3);
        assert_eq!(status(d.path()).unwrap().stage, Stage::Verify);
    }

    #[cfg(unix)]
    #[test]
    fn failed_state_save_leaves_no_stale_passing_record() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempdir().unwrap();
        prepare(d.path(), "- [x] a\n");
        assert_eq!(verify(d.path(), d.path(), &cmd(&["true"]), 5).unwrap(), 0);
        let before = fs::read_to_string(d.path().join("verify.md")).unwrap();
        let state_path = d.path().join("state.toml");
        fs::set_permissions(&state_path, fs::Permissions::from_mode(0o444)).unwrap();
        let c = cmd(&["sh", "-c", "exit 3"]);
        let result = verify(d.path(), d.path(), &c, 6);
        fs::set_permissions(&state_path, fs::Permissions::from_mode(0o644)).unwrap();
        if result.is_ok() {
            // Running as a user who ignores permissions (root): nothing to test.
            return;
        }
        assert_eq!(
            fs::read_to_string(d.path().join("verify.md")).unwrap(),
            before
        );
        let v = State::load(d.path()).unwrap().verification;
        assert!(
            v.as_ref().is_none_or(|v| v.exit_code == 0 && v.at == 5),
            "{v:?}"
        );
    }
}
