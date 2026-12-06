use std::path::{Path, PathBuf};

/// Name of the flow folder.
pub const DIR: &str = "cister";

/// Nearest ancestor of `start` (inclusive) that contains a `cister/` folder.
pub fn find_root(start: &Path) -> Option<PathBuf> {
    start
        .ancestors()
        .find(|dir| dir.join(DIR).is_dir())
        .map(Path::to_path_buf)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_nearest_ancestor_with_cister_dir() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        std::fs::create_dir_all(root.join(DIR)).unwrap();
        let deep = root.join("a/b");
        std::fs::create_dir_all(&deep).unwrap();
        assert_eq!(find_root(&deep), Some(root.to_path_buf()));
    }

    #[test]
    fn none_when_no_ancestor_has_cister_dir() {
        let tmp = tempfile::tempdir().unwrap();
        let deep = tmp.path().join("a/b");
        std::fs::create_dir_all(&deep).unwrap();
        // Assumes no ancestor of the system temp dir contains a `cister/` folder.
        assert_eq!(find_root(&deep), None);
    }
}
