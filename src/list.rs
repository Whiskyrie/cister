//! `cister list`: open changes with their stage, then archived changes.

use crate::root::DIR;
use crate::stage::status;
use crate::{Error, Result};
use std::fs;
use std::path::Path;

/// Text printed by `cister list`.
pub fn render(root: &Path) -> Result<String> {
    let changes = root.join(DIR).join("changes");
    let open = crate::change::open_changes(root)?;
    let archived = archived_changes(&changes.join("archive"))?;
    if open.is_empty() && archived.is_empty() {
        return Ok("no changes yet (run cister new <name>)\n".to_string());
    }
    let mut out = String::from(if open.is_empty() {
        "open: none\n"
    } else {
        "open:\n"
    });
    for name in &open {
        let line = match status(&changes.join(name)) {
            Ok(st) => format!("stage {} of 6: {}", st.stage.number(), st.stage.id()),
            Err(e) => format!("error: {e}"),
        };
        out.push_str(&format!("  {name}  {line}\n"));
    }
    if !archived.is_empty() {
        out.push_str("archived:\n");
        for name in &archived {
            out.push_str(&format!("  {name}\n"));
        }
    }
    Ok(out)
}

fn archived_changes(archive: &Path) -> Result<Vec<String>> {
    if !archive.is_dir() {
        return Ok(Vec::new());
    }
    let mut names = Vec::new();
    for entry in fs::read_dir(archive).map_err(|e| Error::at(archive, e))? {
        let entry = entry.map_err(|e| Error::at(archive, e))?;
        if entry.path().is_dir() {
            names.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    names.sort();
    Ok(names)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project() -> tempfile::TempDir {
        let tmp = tempfile::tempdir().unwrap();
        crate::change::init(tmp.path()).unwrap();
        tmp
    }

    #[test]
    fn lists_open_with_stage_then_archived() {
        let tmp = project();
        let changes = tmp.path().join("cister/changes");
        crate::change::new_change(tmp.path(), "agent-ux").unwrap();
        crate::change::new_change(tmp.path(), "zeta").unwrap();
        fs::create_dir_all(changes.join("archive/2026-12-06-add-login")).unwrap();
        let out = render(tmp.path()).unwrap();
        assert_eq!(
            out,
            "open:\n  agent-ux  stage 1 of 6: explore\n  zeta  stage 1 of 6: explore\narchived:\n  2026-12-06-add-login\n"
        );
    }

    #[test]
    fn says_no_changes_yet_when_empty() {
        let tmp = project();
        assert_eq!(
            render(tmp.path()).unwrap(),
            "no changes yet (run cister new <name>)\n"
        );
    }

    #[test]
    fn corrupt_state_shows_error_and_keeps_listing() {
        let tmp = project();
        let bad = crate::change::new_change(tmp.path(), "bad").unwrap();
        crate::change::new_change(tmp.path(), "good").unwrap();
        fs::write(bad.join("state.toml"), "not toml [").unwrap();
        let out = render(tmp.path()).unwrap();
        assert!(
            out.contains("  bad  error: ") && out.contains("state.toml"),
            "{out}"
        );
        assert!(out.contains("  good  stage 1 of 6: explore"), "{out}");
    }

    #[test]
    fn prints_open_none_when_only_archived() {
        let tmp = project();
        fs::create_dir_all(
            tmp.path()
                .join("cister/changes/archive/2026-12-06-agent-ux"),
        )
        .unwrap();
        assert_eq!(
            render(tmp.path()).unwrap(),
            "open: none\narchived:\n  2026-12-06-agent-ux\n"
        );
    }
}
