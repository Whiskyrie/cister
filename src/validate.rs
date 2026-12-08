//! `cister validate`: the CI check. Fails when a change skipped a gate.

use crate::artifact::{check_aar, check_brief, check_spec, check_tasks, task_counts};
use crate::change::open_changes;
use crate::root::DIR;
use crate::stage::{status, Stage};
use crate::state::{sha256_hex, State};
use crate::{Error, Result};
use std::fs;
use std::path::Path;

/// Checks every open and archived change; returns one line per problem, each starting with
/// `<change name>: `. An empty list means clean. `Err` only when the cister folders cannot be read.
pub fn validate(root: &Path) -> Result<Vec<String>> {
    let changes = root.join(DIR).join("changes");
    let mut problems = Vec::new();
    for name in open_changes(root)? {
        check_open(&changes.join(&name), &name, &mut problems);
    }
    let archive = changes.join("archive");
    if archive.is_dir() {
        let mut names = Vec::new();
        for entry in fs::read_dir(&archive).map_err(|e| Error::at(&archive, e))? {
            let entry = entry.map_err(|e| Error::at(&archive, e))?;
            if entry.path().is_dir() {
                names.push(entry.file_name().to_string_lossy().into_owned());
            }
        }
        names.sort();
        for name in names {
            check_archived(&archive.join(&name), &name, &mut problems);
        }
    }
    Ok(problems)
}

fn check_open(dir: &Path, name: &str, problems: &mut Vec<String>) {
    let stage = match status(dir) {
        Ok(st) => st.stage,
        Err(e) => {
            problems.push(format!("{name}: {e}"));
            return;
        }
    };
    // verify.md only exists because `cister verify` ran at stage verify or later, so a recorded
    // verification keeps it legitimate even when tasks were reopened afterwards.
    let state = State::load(dir).ok();
    let verified = state.as_ref().is_some_and(|s| s.verification.is_some());
    let passed = state
        .as_ref()
        .and_then(|s| s.verification.as_ref())
        .is_some_and(|v| v.exit_code == 0);
    type Check = fn(&str) -> Vec<String>;
    let files: [(&str, Option<Check>, bool); 5] = [
        ("brief.md", Some(check_brief), false),
        ("spec.md", Some(check_spec), stage < Stage::Specify),
        ("tasks.md", Some(check_tasks), stage < Stage::Plan),
        ("verify.md", None, stage < Stage::Verify && !verified),
        ("aar.md", Some(check_aar), stage < Stage::Archive && !passed),
    ];
    for (file, check, ahead) in files {
        let path = dir.join(file);
        if !path.exists() {
            continue;
        }
        if ahead {
            problems.push(format!(
                "{name}: {file} exists before {} is done",
                stage.id()
            ));
            continue;
        }
        let Some(check) = check else { continue };
        match fs::read(&path) {
            Ok(bytes) => {
                let reasons = check(&String::from_utf8_lossy(&bytes));
                if !reasons.is_empty() {
                    problems.push(format!("{name}: {file} is invalid: {}", reasons.join("; ")));
                }
            }
            Err(e) => problems.push(format!("{name}: {}", Error::at(&path, e))),
        }
    }
}

fn check_archived(dir: &Path, name: &str, problems: &mut Vec<String>) {
    let state = match State::load(dir) {
        Ok(s) => s,
        Err(e) => {
            problems.push(format!("{name}: {e}"));
            return;
        }
    };
    for (key, file) in [("brief", "brief.md"), ("spec", "spec.md")] {
        let current = fs::read(dir.join(file)).ok().map(|b| sha256_hex(&b));
        let approved = state.approvals.get(key).map(|a| &a.sha256);
        if approved.is_none() || approved != current.as_ref() {
            problems.push(format!(
                "{name}: {file} has no approval matching its content"
            ));
        }
    }
    match fs::read_to_string(dir.join("tasks.md")) {
        Ok(text) => {
            let (done, total) = task_counts(&text);
            if done != total {
                problems.push(format!(
                    "{name}: tasks.md has unchecked tasks ({done}/{total} done)"
                ));
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            problems.push(format!("{name}: tasks.md is missing"));
        }
        Err(e) => problems.push(format!("{name}: {}", Error::at(&dir.join("tasks.md"), e))),
    }
    match &state.verification {
        None => problems.push(format!("{name}: no verification recorded in state.toml")),
        Some(v) if v.exit_code != 0 => problems.push(format!(
            "{name}: verification failed (exit code {})",
            v.exit_code
        )),
        Some(_) => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{Approval, Verification};
    use tempfile::{tempdir, TempDir};

    const BRIEF: &str = "## What\nx\n## Why\ny\n## Approach\nz\n";
    const SPEC: &str = "## Requirement: A\n### Scenario: s\n";

    fn project() -> TempDir {
        let d = tempdir().unwrap();
        fs::create_dir_all(d.path().join(DIR).join("changes")).unwrap();
        d
    }

    fn change_dir(root: &Path, name: &str) -> std::path::PathBuf {
        let dir = root.join(DIR).join("changes").join(name);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn approve(dir: &Path, key: &str, file: &str) {
        let mut state = State::load(dir).unwrap();
        let bytes = fs::read(dir.join(file)).unwrap();
        state.approvals.insert(
            key.into(),
            Approval {
                sha256: sha256_hex(&bytes),
                at: 1,
            },
        );
        state.save(dir).unwrap();
    }

    fn record_verification(dir: &Path, exit_code: i32) {
        let mut state = State::load(dir).unwrap();
        state.verification = Some(Verification {
            command: "true".into(),
            exit_code,
            at: 2,
            fingerprint: None,
        });
        state.save(dir).unwrap();
    }

    /// A fully finished change inside the archive folder.
    fn archived(root: &Path, name: &str, tasks: &str, exit_code: i32) -> std::path::PathBuf {
        let dir = root.join(DIR).join("changes/archive").join(name);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("brief.md"), BRIEF).unwrap();
        fs::write(dir.join("spec.md"), SPEC).unwrap();
        fs::write(dir.join("tasks.md"), tasks).unwrap();
        fs::write(dir.join("verify.md"), "# Verification\n").unwrap();
        approve(&dir, "brief", "brief.md");
        approve(&dir, "spec", "spec.md");
        record_verification(&dir, exit_code);
        dir
    }

    #[test]
    fn clean_project_with_open_unapproved_change_passes() {
        let d = project();
        let dir = change_dir(d.path(), "add-login");
        fs::write(dir.join("brief.md"), BRIEF).unwrap();
        assert_eq!(validate(d.path()).unwrap(), Vec::<String>::new());
    }

    #[test]
    fn open_change_with_invalid_spec_fails() {
        let d = project();
        let dir = change_dir(d.path(), "add-login");
        fs::write(dir.join("brief.md"), BRIEF).unwrap();
        approve(&dir, "brief", "brief.md");
        fs::write(dir.join("spec.md"), "nothing useful\n").unwrap();
        let problems = validate(d.path()).unwrap();
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].starts_with("add-login: spec.md is invalid"));
    }

    #[test]
    fn open_change_with_spec_before_brief_approval_fails() {
        let d = project();
        let dir = change_dir(d.path(), "add-login");
        fs::write(dir.join("brief.md"), BRIEF).unwrap();
        fs::write(dir.join("spec.md"), SPEC).unwrap();
        let problems = validate(d.path()).unwrap();
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].starts_with("add-login: "));
        assert!(problems[0].contains("spec.md") && problems[0].contains("explore"));
    }

    #[test]
    fn open_change_with_corrupt_state_fails_naming_file() {
        let d = project();
        let dir = change_dir(d.path(), "add-login");
        fs::write(dir.join("state.toml"), "this is = = not toml").unwrap();
        let problems = validate(d.path()).unwrap();
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].starts_with("add-login: "));
        assert!(problems[0].contains("state.toml"));
    }

    #[test]
    fn archived_change_with_edited_brief_fails() {
        let d = project();
        let dir = archived(d.path(), "2026-12-06-add-login", "- [x] a\n", 0);
        fs::write(dir.join("brief.md"), format!("{BRIEF}edited\n")).unwrap();
        let problems = validate(d.path()).unwrap();
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].starts_with("2026-12-06-add-login: brief.md"));
    }

    #[test]
    fn archived_change_with_unchecked_task_fails() {
        let d = project();
        archived(d.path(), "2026-12-06-add-login", "- [x] a\n- [ ] b\n", 0);
        let problems = validate(d.path()).unwrap();
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("tasks.md"));
    }

    #[test]
    fn archived_change_with_failed_verification_fails() {
        let d = project();
        archived(d.path(), "2026-12-06-add-login", "- [x] a\n", 1);
        let problems = validate(d.path()).unwrap();
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("verification"));
    }

    #[test]
    fn properly_archived_change_passes() {
        let d = project();
        archived(d.path(), "2026-12-06-add-login", "- [x] a\n", 0);
        assert_eq!(validate(d.path()).unwrap(), Vec::<String>::new());
    }

    const ARCH: &str = "2026-12-06-add-login";

    fn only_problem(root: &Path) -> String {
        let problems = validate(root).unwrap();
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            problems[0].starts_with(&format!("{ARCH}: ")),
            "{problems:?}"
        );
        problems.into_iter().next().unwrap()
    }

    #[test]
    fn open_change_with_tasks_before_spec_approval_fails() {
        let d = project();
        let dir = change_dir(d.path(), "add-login");
        fs::write(dir.join("brief.md"), BRIEF).unwrap();
        approve(&dir, "brief", "brief.md");
        fs::write(dir.join("spec.md"), SPEC).unwrap();
        fs::write(dir.join("tasks.md"), "- [ ] a\n").unwrap();
        let problems = validate(d.path()).unwrap();
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("tasks.md exists before specify"));
    }

    #[test]
    fn open_change_with_verify_before_tasks_done_fails() {
        let d = project();
        let dir = change_dir(d.path(), "add-login");
        fs::write(dir.join("brief.md"), BRIEF).unwrap();
        fs::write(dir.join("spec.md"), SPEC).unwrap();
        fs::write(dir.join("tasks.md"), "- [ ] a\n").unwrap();
        approve(&dir, "brief", "brief.md");
        approve(&dir, "spec", "spec.md");
        fs::write(dir.join("verify.md"), "# Verification\n").unwrap();
        let problems = validate(d.path()).unwrap();
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("verify.md exists before implement"));
    }

    #[test]
    fn open_change_with_aar_before_verify_fails() {
        let d = project();
        let dir = change_dir(d.path(), "add-login");
        fs::write(dir.join("brief.md"), BRIEF).unwrap();
        fs::write(dir.join("spec.md"), SPEC).unwrap();
        fs::write(dir.join("tasks.md"), "- [ ] a\n").unwrap();
        approve(&dir, "brief", "brief.md");
        approve(&dir, "spec", "spec.md");
        fs::write(dir.join("aar.md"), "## Expected\na\n").unwrap();
        let problems = validate(d.path()).unwrap();
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            problems[0].contains("aar.md exists before implement"),
            "{problems:?}"
        );
    }

    #[test]
    fn open_change_with_aar_before_a_passing_verify_fails() {
        let d = project();
        let dir = change_dir(d.path(), "add-login");
        fs::write(dir.join("brief.md"), BRIEF).unwrap();
        fs::write(dir.join("spec.md"), SPEC).unwrap();
        fs::write(dir.join("tasks.md"), "- [x] a\n").unwrap();
        approve(&dir, "brief", "brief.md");
        approve(&dir, "spec", "spec.md");
        fs::write(dir.join("aar.md"), "## Expected\na\n").unwrap();
        let problems = validate(d.path()).unwrap();
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            problems[0].contains("aar.md exists before verify"),
            "{problems:?}"
        );
        crate::verify::verify(d.path(), &dir, &["false".to_string()], 3).unwrap();
        let problems = validate(d.path()).unwrap();
        assert!(
            problems[0].contains("aar.md exists before verify"),
            "{problems:?}"
        );
    }

    #[test]
    fn open_change_with_invalid_aar_fails() {
        let d = project();
        let dir = change_dir(d.path(), "add-login");
        fs::write(dir.join("brief.md"), BRIEF).unwrap();
        fs::write(dir.join("spec.md"), SPEC).unwrap();
        fs::write(dir.join("tasks.md"), "- [x] a\n").unwrap();
        approve(&dir, "brief", "brief.md");
        approve(&dir, "spec", "spec.md");
        crate::verify::verify(d.path(), &dir, &["true".to_string()], 3).unwrap();
        fs::write(dir.join("aar.md"), "## Expected\na\n").unwrap();
        let problems = validate(d.path()).unwrap();
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("aar.md is invalid"), "{problems:?}");
    }

    #[test]
    fn reopened_tasks_after_a_verify_run_are_not_a_problem() {
        let d = project();
        let dir = change_dir(d.path(), "add-login");
        fs::write(dir.join("brief.md"), BRIEF).unwrap();
        fs::write(dir.join("spec.md"), SPEC).unwrap();
        fs::write(dir.join("tasks.md"), "- [x] a\n").unwrap();
        approve(&dir, "brief", "brief.md");
        approve(&dir, "spec", "spec.md");
        crate::verify::verify(d.path(), &dir, &["false".to_string()], 3).unwrap();
        fs::write(dir.join("tasks.md"), "- [x] a\n- [ ] fix the failure\n").unwrap();
        assert_eq!(validate(d.path()).unwrap(), Vec::<String>::new());
    }

    #[test]
    fn archived_change_with_edited_spec_fails() {
        let d = project();
        let dir = archived(d.path(), ARCH, "- [x] a\n", 0);
        fs::write(dir.join("spec.md"), format!("{SPEC}### Scenario: t\n")).unwrap();
        assert!(only_problem(d.path()).contains("spec.md"));
    }

    #[test]
    fn archived_change_without_approval_fails() {
        let d = project();
        let dir = archived(d.path(), ARCH, "- [x] a\n", 0);
        let mut state = State::load(&dir).unwrap();
        state.approvals.remove("brief");
        state.save(&dir).unwrap();
        assert!(only_problem(d.path()).contains("brief.md"));
    }

    #[test]
    fn archived_change_without_verification_fails() {
        let d = project();
        let dir = archived(d.path(), ARCH, "- [x] a\n", 0);
        let mut state = State::load(&dir).unwrap();
        state.verification = None;
        state.save(&dir).unwrap();
        assert!(only_problem(d.path()).contains("verification"));
    }

    #[test]
    fn archived_change_without_tasks_file_fails() {
        let d = project();
        let dir = archived(d.path(), ARCH, "- [x] a\n", 0);
        fs::remove_file(dir.join("tasks.md")).unwrap();
        assert!(only_problem(d.path()).contains("tasks.md is missing"));
    }

    #[test]
    fn archived_change_with_unreadable_tasks_reports_error() {
        let d = project();
        let dir = archived(d.path(), ARCH, "- [x] a\n", 0);
        fs::remove_file(dir.join("tasks.md")).unwrap();
        fs::create_dir(dir.join("tasks.md")).unwrap();
        let p = only_problem(d.path());
        assert!(p.contains("tasks.md") && !p.contains("is missing"), "{p}");
    }

    #[test]
    fn archived_change_with_corrupt_state_fails_naming_file() {
        let d = project();
        let dir = archived(d.path(), ARCH, "- [x] a\n", 0);
        fs::write(dir.join("state.toml"), "= = bad").unwrap();
        assert!(only_problem(d.path()).contains("state.toml"));
    }

    #[test]
    fn archived_change_with_missing_brief_and_no_approval_fails() {
        let d = project();
        let dir = archived(d.path(), ARCH, "- [x] a\n", 0);
        fs::remove_file(dir.join("brief.md")).unwrap();
        let mut state = State::load(&dir).unwrap();
        state.approvals.remove("brief");
        state.save(&dir).unwrap();
        assert!(only_problem(d.path()).contains("brief.md"));
    }
}
