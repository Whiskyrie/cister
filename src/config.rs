//! Optional `cister/config.toml`: project settings such as the saved test command.

use crate::root::DIR;
use crate::{Error, Result};
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

/// The saved `test_command`, or `None` when there is no config file or no key.
pub fn test_command(root: &Path) -> Result<Option<Vec<String>>> {
    let path = root.join(DIR).join("config.toml");
    let text = match fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(Error::at(&path, e)),
    };
    let value: toml::Table = text.parse().map_err(|e| Error::at(&path, e))?;
    let Some(raw) = value.get("test_command") else {
        return Ok(None);
    };
    let bad = || Error::at(&path, "test_command must be a non-empty array of strings");
    let items = raw.as_array().ok_or_else(bad)?;
    let command = items
        .iter()
        .map(|v| v.as_str().map(str::to_string))
        .collect::<Option<Vec<_>>>()
        .ok_or_else(bad)?;
    if command.is_empty() {
        return Err(bad());
    }
    Ok(Some(command))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(config: Option<&str>) -> tempfile::TempDir {
        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("cister/changes")).unwrap();
        if let Some(text) = config {
            fs::write(tmp.path().join("cister/config.toml"), text).unwrap();
        }
        tmp
    }

    #[test]
    fn missing_config_has_no_test_command() {
        assert_eq!(test_command(project(None).path()).unwrap(), None);
        assert_eq!(
            test_command(project(Some("other = 1\n")).path()).unwrap(),
            None
        );
    }

    #[test]
    fn reads_test_command_array() {
        let tmp = project(Some("test_command = [\"cargo\", \"test\"]\n"));
        assert_eq!(
            test_command(tmp.path()).unwrap(),
            Some(vec!["cargo".to_string(), "test".to_string()])
        );
    }

    #[test]
    fn invalid_toml_errors_naming_config() {
        let tmp = project(Some("test_command = [\n"));
        let err = test_command(tmp.path()).unwrap_err().to_string();
        assert!(err.contains("config.toml"), "{err}");
    }

    #[test]
    fn empty_or_non_string_test_command_errors() {
        for text in [
            "test_command = []\n",
            "test_command = \"cargo test\"\n",
            "test_command = [\"cargo\", 1]\n",
        ] {
            let tmp = project(Some(text));
            let err = test_command(tmp.path()).unwrap_err().to_string();
            assert!(err.contains("config.toml"), "{text}: {err}");
        }
    }
}
