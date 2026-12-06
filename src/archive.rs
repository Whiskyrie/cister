//! `cister archive`: keeps the spec in `cister/specs/` and moves the change into a dated archive.

use crate::root::DIR;
use crate::stage::{status, Stage};
use crate::{Error, Result};
use std::fs;
use std::path::{Path, PathBuf};

/// Civil date (UTC) for a Unix timestamp, via the days-from-civil algorithm.
pub fn ymd_utc(unix_secs: u64) -> (i32, u32, u32) {
    let z = (unix_secs / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    let y = (yoe + era * 400 + i64::from(m <= 2)) as i32;
    (y, m, d)
}

/// Archives change `name`: copies its spec to `cister/specs/<name>.md` and moves the folder
/// to `cister/changes/archive/YYYY-MM-DD-<name>`. Returns the destination folder.
pub fn archive(root: &Path, name: &str, now: u64) -> Result<PathBuf> {
    let base = root.join(DIR);
    let change_dir = base.join("changes").join(name);
    let st = status(&change_dir)?;
    if st.stage != Stage::Archive {
        return Err(Error::msg(format!(
            "cannot archive at stage {}",
            st.stage.id()
        )));
    }
    let (y, m, d) = ymd_utc(now);
    let archive_dir = base.join("changes").join("archive");
    let dest = archive_dir.join(format!("{y:04}-{m:02}-{d:02}-{name}"));
    if dest.exists() {
        return Err(Error::at(&dest, "archive destination already exists"));
    }
    fs::create_dir_all(&archive_dir).map_err(|e| Error::at(&archive_dir, e))?;
    let specs_dir = base.join("specs");
    fs::create_dir_all(&specs_dir).map_err(|e| Error::at(&specs_dir, e))?;
    let spec_dest = specs_dir.join(format!("{name}.md"));
    fs::copy(change_dir.join("spec.md"), &spec_dest).map_err(|e| Error::at(&spec_dest, e))?;
    fs::rename(&change_dir, &dest).map_err(|e| Error::at(&dest, e))?;
    Ok(dest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::root::DIR;
    use crate::state::{sha256_hex, Approval, State, Verification};
    use std::fs;
    use std::path::Path;
    use tempfile::tempdir;

    const BRIEF: &str = "## What\nx\n## Why\ny\n## Approach\nz\n";
    const SPEC: &str = "## Requirement: A\n### Scenario: s\n";
    const NOW: u64 = 1_796_515_200;

    /// Builds `cister/changes/<name>` at stage Archive (or Implement when `done` is false).
    fn make_change(root: &Path, name: &str, done: bool) {
        let dir = root.join(DIR).join("changes").join(name);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("brief.md"), BRIEF).unwrap();
        fs::write(dir.join("spec.md"), SPEC).unwrap();
        fs::write(
            dir.join("tasks.md"),
            if done { "- [x] a\n" } else { "- [ ] a\n" },
        )
        .unwrap();
        fs::write(dir.join("verify.md"), "# Verification\n").unwrap();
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
        state.verification = Some(Verification {
            command: "true".into(),
            exit_code: 0,
            at: 2,
        });
        state.save(&dir).unwrap();
    }

    #[test]
    fn ymd_known_dates() {
        assert_eq!(ymd_utc(0), (1970, 1, 1));
        assert_eq!(ymd_utc(1_709_164_800), (2024, 2, 29));
        assert_eq!(ymd_utc(1_796_515_200), (2026, 12, 6));
    }

    #[test]
    fn archive_moves_change_and_copies_spec() {
        let d = tempdir().unwrap();
        make_change(d.path(), "add-login", true);
        let dest = archive(d.path(), "add-login", NOW).unwrap();
        let expected = d
            .path()
            .join(DIR)
            .join("changes/archive/2026-12-06-add-login");
        assert_eq!(dest, expected);
        assert!(!d.path().join(DIR).join("changes/add-login").exists());
        assert!(dest.join("brief.md").exists());
        assert!(dest.join("spec.md").exists());
        assert!(dest.join("tasks.md").exists());
        assert!(dest.join("verify.md").exists());
        let spec = fs::read_to_string(d.path().join(DIR).join("specs/add-login.md")).unwrap();
        assert_eq!(spec, SPEC);
    }

    #[test]
    fn archive_before_ready_errors() {
        let d = tempdir().unwrap();
        make_change(d.path(), "add-login", false);
        let err = archive(d.path(), "add-login", NOW).unwrap_err();
        assert!(err.to_string().contains("cannot archive at stage"), "{err}");
        assert!(d.path().join(DIR).join("changes/add-login").exists());
        assert!(!d.path().join(DIR).join("specs/add-login.md").exists());
    }

    #[test]
    fn archive_refuses_existing_destination() {
        let d = tempdir().unwrap();
        make_change(d.path(), "add-login", true);
        let dest = d
            .path()
            .join(DIR)
            .join("changes/archive/2026-12-06-add-login");
        fs::create_dir_all(&dest).unwrap();
        let err = archive(d.path(), "add-login", NOW).unwrap_err();
        assert!(err.to_string().contains("2026-12-06-add-login"), "{err}");
        assert!(d.path().join(DIR).join("changes/add-login").exists());
        assert!(!d.path().join(DIR).join("specs/add-login.md").exists());
    }
}
