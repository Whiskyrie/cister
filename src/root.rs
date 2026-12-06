use std::path::{Path, PathBuf};

/// Name of the flow folder.
pub const DIR: &str = "cister";

/// Nearest ancestor of `start` (inclusive) that contains a `cister/changes/` folder.
/// A bare `cister/` is not enough: harness skill folders and source modules use that name.
pub fn find_root(start: &Path) -> Option<PathBuf> {
    start
        .ancestors()
        .find(|dir| dir.join(DIR).join("changes").is_dir())
        .map(Path::to_path_buf)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_nearest_ancestor_with_cister_dir() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        std::fs::create_dir_all(root.join(DIR).join("changes")).unwrap();
        let deep = root.join("a/b");
        std::fs::create_dir_all(&deep).unwrap();
        assert_eq!(find_root(&deep), Some(root.to_path_buf()));
    }

    #[test]
    fn none_when_no_ancestor_has_cister_dir() {
        let tmp = tempfile::tempdir().unwrap();
        let deep = tmp.path().join("a/b");
        std::fs::create_dir_all(&deep).unwrap();
        // Assumes no ancestor of the system temp dir contains a `cister/changes/` folder.
/// A bare `cister/` is not enough: harness skill folders and source modules use that name.
        assert_eq!(find_root(&deep), None);
    }

    #[test]
    fn harness_skill_folder_is_not_a_project_root() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        crate::change::init(root).unwrap();
        crate::harness::install(root, crate::harness::Harness::Claude).unwrap();
        let skills = root.join(".claude/skills");
        assert_eq!(find_root(&skills), Some(root.to_path_buf()));
        assert_eq!(find_root(&skills.join("cister")), Some(root.to_path_buf()));
    }

    #[test]
    fn source_module_named_cister_is_not_a_project_root() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        crate::change::init(root).unwrap();
        let module = root.join("src/cister");
        std::fs::create_dir_all(&module).unwrap();
        assert_eq!(find_root(&module), Some(root.to_path_buf()));
    }
}
