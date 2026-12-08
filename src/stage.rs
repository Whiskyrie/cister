//! Derives the current stage of a change from the files in its folder.

use crate::artifact::{check_aar, check_brief, check_spec, check_tasks, task_counts};
use crate::state::{sha256_hex, State};
use crate::verify::fingerprint;
use crate::{Error, Result};
use std::io::ErrorKind;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stage {
    Explore,
    Specify,
    Plan,
    Implement,
    Verify,
    Archive,
}

impl Stage {
    /// Position in the workflow, 1 to 6.
    pub fn number(&self) -> u8 {
        *self as u8 + 1
    }

    pub fn id(&self) -> &'static str {
        match self {
            Stage::Explore => "explore",
            Stage::Specify => "specify",
            Stage::Plan => "plan",
            Stage::Implement => "implement",
            Stage::Verify => "verify",
            Stage::Archive => "archive",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Detail {
    Missing(&'static str),
    Invalid(&'static str, Vec<String>),
    AwaitingApproval(&'static str),
    Tasks {
        done: usize,
        total: usize,
    },
    NeedsVerify,
    /// A passing verification whose fingerprint no longer matches the project.
    Stale,
    Ready,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Status {
    pub stage: Stage,
    pub detail: Detail,
}

fn done(stage: Stage, detail: Detail) -> Result<Status> {
    Ok(Status { stage, detail })
}

/// Raw bytes of a file in the change folder; `None` when it does not exist.
fn read(change_dir: &Path, name: &str) -> Result<Option<Vec<u8>>> {
    let path = change_dir.join(name);
    match std::fs::read(&path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(Error::at(&path, e)),
    }
}

/// Checks one artifact that needs validation and approval.
/// Returns the blocking detail, or `None` when the artifact is approved.
fn gate(
    change_dir: &Path,
    state: &State,
    file: &'static str,
    key: &str,
    check: fn(&str) -> Vec<String>,
) -> Result<Option<Detail>> {
    let Some(bytes) = read(change_dir, file)? else {
        return Ok(Some(Detail::Missing(file)));
    };
    let reasons = check(&String::from_utf8_lossy(&bytes));
    if !reasons.is_empty() {
        return Ok(Some(Detail::Invalid(file, reasons)));
    }
    let approved = state
        .approvals
        .get(key)
        .is_some_and(|a| a.sha256 == sha256_hex(&bytes));
    Ok((!approved).then_some(Detail::AwaitingApproval(file)))
}

/// Derives the stage and what it is waiting for; the first matching rule decides.
pub fn status(change_dir: &Path) -> Result<Status> {
    let state = State::load(change_dir)?;
    if let Some(d) = gate(change_dir, &state, "brief.md", "brief", check_brief)? {
        return done(Stage::Explore, d);
    }
    if let Some(d) = gate(change_dir, &state, "spec.md", "spec", check_spec)? {
        return done(Stage::Specify, d);
    }
    let Some(tasks) = read(change_dir, "tasks.md")? else {
        return done(Stage::Plan, Detail::Missing("tasks.md"));
    };
    let tasks = String::from_utf8_lossy(&tasks);
    let reasons = check_tasks(&tasks);
    if !reasons.is_empty() {
        return done(Stage::Plan, Detail::Invalid("tasks.md", reasons));
    }
    let (n_done, total) = task_counts(&tasks);
    if n_done < total {
        return done(
            Stage::Implement,
            Detail::Tasks {
                done: n_done,
                total,
            },
        );
    }
    let Some(v) = state.verification.as_ref().filter(|v| v.exit_code == 0) else {
        return done(Stage::Verify, Detail::NeedsVerify);
    };
    if read(change_dir, "verify.md")?.is_none() {
        return done(Stage::Verify, Detail::NeedsVerify);
    }
    if let Some(recorded) = &v.fingerprint {
        // An open change lives at <root>/cister/changes/<name>.
        let root = change_dir
            .parent()
            .and_then(Path::parent)
            .and_then(Path::parent);
        if root.and_then(fingerprint).as_ref() != Some(recorded) {
            return done(Stage::Verify, Detail::Stale);
        }
    }
    let Some(aar) = read(change_dir, "aar.md")? else {
        return done(Stage::Archive, Detail::Missing("aar.md"));
    };
    let reasons = check_aar(&String::from_utf8_lossy(&aar));
    if !reasons.is_empty() {
        return done(Stage::Archive, Detail::Invalid("aar.md", reasons));
    }
    done(Stage::Archive, Detail::Ready)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{sha256_hex, Approval, State};
    use std::fs;
    use std::path::Path;
    use tempfile::{tempdir, TempDir};

    const BRIEF: &str = "## What\nx\n## Why\ny\n## Approach\nz\n";
    const SPEC: &str = "## Requirement: A\n### Scenario: s\n";
    const AAR: &str = "## Expected\na\n## Actual\nb\n## Why\nc\n## Next\nd\n";

    fn write(dir: &Path, name: &str, text: &str) {
        fs::write(dir.join(name), text).unwrap();
    }

    /// Records an approval of the file's current content in state.toml.
    fn approve(dir: &Path, key: &str, file: &str) {
        let mut state = State::load(dir).unwrap();
        let bytes = fs::read(dir.join(file)).unwrap();
        state.approvals.insert(
            key.to_string(),
            Approval {
                sha256: sha256_hex(&bytes),
                at: 1,
            },
        );
        state.save(dir).unwrap();
    }

    fn check(dir: &TempDir, stage: Stage, detail: Detail) {
        assert_eq!(status(dir.path()).unwrap(), Status { stage, detail });
    }

    fn with_brief() -> TempDir {
        let d = tempdir().unwrap();
        write(d.path(), "brief.md", BRIEF);
        approve(d.path(), "brief", "brief.md");
        d
    }

    fn with_spec() -> TempDir {
        let d = with_brief();
        write(d.path(), "spec.md", SPEC);
        approve(d.path(), "spec", "spec.md");
        d
    }

    #[test]
    fn row1_brief_missing() {
        check(
            &tempdir().unwrap(),
            Stage::Explore,
            Detail::Missing("brief.md"),
        );
    }

    #[test]
    fn row2_brief_invalid() {
        let d = tempdir().unwrap();
        write(d.path(), "brief.md", "## What\nx\n");
        let s = status(d.path()).unwrap();
        assert_eq!(s.stage, Stage::Explore);
        assert!(matches!(s.detail, Detail::Invalid("brief.md", ref r) if r.len() == 2));
    }

    #[test]
    fn row3_brief_awaiting_approval() {
        let d = tempdir().unwrap();
        write(d.path(), "brief.md", BRIEF);
        check(&d, Stage::Explore, Detail::AwaitingApproval("brief.md"));
    }

    #[test]
    fn row4_spec_missing() {
        check(&with_brief(), Stage::Specify, Detail::Missing("spec.md"));
    }

    #[test]
    fn row5_spec_invalid() {
        let d = with_brief();
        write(d.path(), "spec.md", "nothing");
        let s = status(d.path()).unwrap();
        assert_eq!(s.stage, Stage::Specify);
        assert!(matches!(s.detail, Detail::Invalid("spec.md", _)));
    }

    #[test]
    fn row6_spec_awaiting_approval() {
        let d = with_brief();
        write(d.path(), "spec.md", SPEC);
        check(&d, Stage::Specify, Detail::AwaitingApproval("spec.md"));
    }

    #[test]
    fn row7_tasks_missing() {
        check(&with_spec(), Stage::Plan, Detail::Missing("tasks.md"));
    }

    #[test]
    fn row8_tasks_invalid() {
        let d = with_spec();
        write(d.path(), "tasks.md", "no boxes");
        let s = status(d.path()).unwrap();
        assert_eq!(s.stage, Stage::Plan);
        assert!(matches!(s.detail, Detail::Invalid("tasks.md", _)));
    }

    #[test]
    fn row9_tasks_unchecked() {
        let d = with_spec();
        write(d.path(), "tasks.md", "- [x] a\n- [ ] b\n");
        check(&d, Stage::Implement, Detail::Tasks { done: 1, total: 2 });
    }

    #[test]
    fn row10_needs_verify() {
        let d = with_spec();
        write(d.path(), "tasks.md", "- [x] a\n");
        check(&d, Stage::Verify, Detail::NeedsVerify);
    }

    #[test]
    fn row10_failed_or_unreported_verification_needs_verify() {
        let d = with_spec();
        write(d.path(), "tasks.md", "- [x] a\n");
        let mut state = State::load(d.path()).unwrap();
        state.verification = Some(crate::state::Verification {
            command: "c".into(),
            exit_code: 1,
            at: 1,
            fingerprint: None,
        });
        state.save(d.path()).unwrap();
        write(d.path(), "verify.md", "report");
        check(&d, Stage::Verify, Detail::NeedsVerify);
        state.verification.as_mut().unwrap().exit_code = 0;
        state.save(d.path()).unwrap();
        fs::remove_file(d.path().join("verify.md")).unwrap();
        check(&d, Stage::Verify, Detail::NeedsVerify);
    }

    fn verified() -> TempDir {
        let d = with_spec();
        write(d.path(), "tasks.md", "- [x] a\n");
        let mut state = State::load(d.path()).unwrap();
        state.verification = Some(crate::state::Verification {
            command: "c".into(),
            exit_code: 0,
            at: 1,
            fingerprint: None,
        });
        state.save(d.path()).unwrap();
        write(d.path(), "verify.md", "report");
        d
    }

    #[test]
    fn row11_aar_missing() {
        check(&verified(), Stage::Archive, Detail::Missing("aar.md"));
    }

    #[test]
    fn row12_aar_invalid() {
        let d = verified();
        write(d.path(), "aar.md", "## Expected\na\n");
        let s = status(d.path()).unwrap();
        assert_eq!(s.stage, Stage::Archive);
        assert!(matches!(s.detail, Detail::Invalid("aar.md", ref r) if r.len() == 3));
    }

    #[test]
    fn row13_ready() {
        let d = verified();
        write(d.path(), "aar.md", AAR);
        check(&d, Stage::Archive, Detail::Ready);
    }

    #[test]
    fn recorded_fingerprint_without_a_project_root_is_stale() {
        let d = verified();
        let mut state = State::load(d.path()).unwrap();
        state.verification.as_mut().unwrap().fingerprint = Some("x".into());
        state.save(d.path()).unwrap();
        check(&d, Stage::Verify, Detail::Stale);
    }

    #[test]
    fn approval_drops_when_file_changes() {
        let d = with_brief();
        write(d.path(), "brief.md", &format!("{BRIEF}more\n"));
        check(&d, Stage::Explore, Detail::AwaitingApproval("brief.md"));
    }

    #[test]
    fn stages_are_numbered_and_ordered() {
        assert_eq!(Stage::Explore.number(), 1);
        assert_eq!(Stage::Archive.number(), 6);
        assert_eq!(Stage::Verify.id(), "verify");
        assert!(Stage::Implement < Stage::Verify);
    }
}
