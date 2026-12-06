//! `cister approve`: records human approval of brief.md or spec.md.

use crate::stage::{status, Detail, Stage};
use crate::state::{sha256_hex, Approval, State};
use crate::{Error, Result};
use std::fs;
use std::path::Path;

/// Approves the artifact awaiting approval, binding the approval to its SHA-256.
/// Returns the file name that was approved.
pub fn approve(change_dir: &Path, now: u64) -> Result<&'static str> {
    let st = status(change_dir)?;
    if st.stage > Stage::Specify {
        return Err(Error::msg(format!(
            "nothing to approve at stage {}",
            st.stage.id()
        )));
    }
    let file = match st.detail {
        Detail::AwaitingApproval(file) => file,
        Detail::Invalid(f, _) => return Err(Error::msg(format!("{f} is invalid"))),
        Detail::Missing(f) => return Err(Error::msg(format!("{f} is missing"))),
        _ => {
            return Err(Error::msg(format!(
                "nothing to approve at stage {}",
                st.stage.id()
            )))
        }
    };
    let path = change_dir.join(file);
    let bytes = fs::read(&path).map_err(|e| Error::at(&path, e))?;
    let key = if file == "brief.md" { "brief" } else { "spec" };
    let mut state = State::load(change_dir)?;
    state.approvals.insert(
        key.to_string(),
        Approval {
            sha256: sha256_hex(&bytes),
            at: now,
        },
    );
    state.save(change_dir)?;
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stage::{status, Detail, Stage};
    use std::fs;
    use tempfile::tempdir;

    const BRIEF: &str = "## What\nx\n## Why\ny\n## Approach\nz\n";

    #[test]
    fn approve_valid_brief_moves_to_specify() {
        let d = tempdir().unwrap();
        fs::write(d.path().join("brief.md"), BRIEF).unwrap();
        assert_eq!(approve(d.path(), 42).unwrap(), "brief.md");
        let state = crate::state::State::load(d.path()).unwrap();
        assert_eq!(state.approvals["brief"].at, 42);
        let s = status(d.path()).unwrap();
        assert_eq!(s.stage, Stage::Specify);
        assert_eq!(s.detail, Detail::Missing("spec.md"));
    }

    #[test]
    fn approve_invalid_brief_errors_and_writes_nothing() {
        let d = tempdir().unwrap();
        fs::write(d.path().join("brief.md"), "## What\nx\n").unwrap();
        let err = approve(d.path(), 1).unwrap_err();
        assert!(err.to_string().contains("brief.md is invalid"), "{err}");
        assert!(!d.path().join("state.toml").exists());
    }

    #[test]
    fn approve_at_plan_stage_errors() {
        let d = tempdir().unwrap();
        fs::write(d.path().join("brief.md"), BRIEF).unwrap();
        approve(d.path(), 1).unwrap();
        fs::write(
            d.path().join("spec.md"),
            "## Requirement: A\n### Scenario: s\n",
        )
        .unwrap();
        approve(d.path(), 2).unwrap();
        let err = approve(d.path(), 3).unwrap_err();
        assert!(
            err.to_string().contains("nothing to approve at stage plan"),
            "{err}"
        );
        fs::write(d.path().join("tasks.md"), "- [ ] a\n").unwrap();
        let err = approve(d.path(), 4).unwrap_err();
        assert!(
            err.to_string()
                .contains("nothing to approve at stage implement"),
            "{err}"
        );
    }
}
