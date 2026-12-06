use crate::root::DIR;
use crate::{Error, Result};
use std::fs;
use std::path::{Path, PathBuf};

const ARCHIVE: &str = "archive";

fn changes_dir(root: &Path) -> PathBuf {
    root.join(DIR).join("changes")
}

/// Change names: lowercase letters, digits and `-`, starting with a letter or digit, not `archive`.
pub fn valid_name(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(c) if c.is_ascii_lowercase() || c.is_ascii_digit() => {}
        _ => return false,
    }
    name != ARCHIVE && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Create `cister/specs/` and `cister/changes/`. Idempotent.
pub fn init(root: &Path) -> Result<()> {
    for dir in [root.join(DIR).join("specs"), changes_dir(root)] {
        fs::create_dir_all(&dir).map_err(|e| Error::at(&dir, e))?;
    }
    Ok(())
}

/// Create `cister/changes/<name>/` and return its path.
pub fn new_change(root: &Path, name: &str) -> Result<PathBuf> {
    if !valid_name(name) {
        return Err(Error::msg(format!(
            "invalid change name '{name}': use lowercase letters, digits and '-', starting with a letter or digit (not 'archive')"
        )));
    }
    let dir = changes_dir(root).join(name);
    if dir.exists() {
        return Err(Error::at(&dir, "change already exists"));
    }
    fs::create_dir_all(&dir).map_err(|e| Error::at(&dir, e))?;
    Ok(dir)
}

/// Names of open changes, sorted, without `archive`.
pub fn open_changes(root: &Path) -> Result<Vec<String>> {
    let dir = changes_dir(root);
    let entries = fs::read_dir(&dir).map_err(|e| Error::at(&dir, e))?;
    let mut names = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| Error::at(&dir, e))?;
        if !entry.path().is_dir() {
            continue;
        }
        if let Some(name) = entry.file_name().to_str() {
            if name != ARCHIVE {
                names.push(name.to_string());
            }
        }
    }
    names.sort();
    Ok(names)
}

/// Resolve the change to act on: the explicit name (must be open) or the only open change.
pub fn resolve(root: &Path, name: Option<&str>) -> Result<String> {
    let open = open_changes(root)?;
    match name {
        Some(n) => {
            if open.iter().any(|o| o == n) {
                Ok(n.to_string())
            } else {
                Err(Error::msg(format!("change '{n}' is not open")))
            }
        }
        None => match open.len() {
            0 => Err(Error::msg("no open changes (run `cister new <name>`)")),
            1 => Ok(open.into_iter().next().unwrap()),
            _ => Err(Error::msg(format!(
                "several open changes, pass one explicitly: {}",
                open.join(", ")
            ))),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> (tempfile::TempDir, PathBuf) {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("proj");
        fs::create_dir_all(&root).unwrap();
        init(&root).unwrap();
        (tmp, root)
    }

    #[test]
    fn init_is_idempotent() {
        let (_tmp, root) = setup();
        assert!(init(&root).is_ok());
        assert!(root.join("cister/specs").is_dir());
        assert!(root.join("cister/changes").is_dir());
    }

    #[test]
    fn new_change_creates_dir() {
        let (_tmp, root) = setup();
        let dir = new_change(&root, "add-login").unwrap();
        assert!(dir.is_dir());
        assert!(root.join("cister/changes/add-login").is_dir());
    }

    #[test]
    fn new_change_rejects_bad_names() {
        let (_tmp, root) = setup();
        for bad in ["../x", "a/b", "archive", "", "Add Login", "-x"] {
            assert!(new_change(&root, bad).is_err(), "{bad}");
        }
        assert!(!root.parent().unwrap().join("x").exists());
    }

    #[test]
    fn new_change_rejects_duplicate() {
        let (_tmp, root) = setup();
        new_change(&root, "a").unwrap();
        assert!(new_change(&root, "a").is_err());
    }

    #[test]
    fn resolve_none_with_one_open_returns_it() {
        let (_tmp, root) = setup();
        new_change(&root, "only").unwrap();
        assert_eq!(resolve(&root, None).unwrap(), "only");
    }

    #[test]
    fn resolve_none_with_two_open_errors_listing_both() {
        let (_tmp, root) = setup();
        new_change(&root, "one").unwrap();
        new_change(&root, "two").unwrap();
        let msg = resolve(&root, None).unwrap_err().to_string();
        assert!(msg.contains("one") && msg.contains("two"), "{msg}");
    }

    #[test]
    fn resolve_none_with_zero_open_errors() {
        let (_tmp, root) = setup();
        fs::create_dir_all(root.join("cister/changes/archive")).unwrap();
        assert!(resolve(&root, None).is_err());
        assert_eq!(open_changes(&root).unwrap(), Vec::<String>::new());
    }

    #[test]
    fn resolve_explicit_must_be_open() {
        let (_tmp, root) = setup();
        new_change(&root, "a").unwrap();
        assert_eq!(resolve(&root, Some("a")).unwrap(), "a");
        assert!(resolve(&root, Some("b")).is_err());
    }
}
