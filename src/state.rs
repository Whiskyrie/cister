//! The per-change `state.toml`: approvals and the last verification.

use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::Path;

const FILE: &str = "state.toml";

/// Lowercase hex SHA-256 of `bytes`.
pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Approval {
    pub sha256: String,
    /// Unix seconds.
    pub at: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Verification {
    pub command: String,
    pub exit_code: i32,
    /// Unix seconds.
    pub at: u64,
    /// `verify::fingerprint` of the project when the command finished; absent outside git.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fingerprint: Option<String>,
}

#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct State {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub approvals: BTreeMap<String, Approval>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verification: Option<Verification>,
}

impl State {
    /// Reads `state.toml` from the change folder; a missing file is the default state.
    pub fn load(change_dir: &Path) -> Result<State> {
        let path = change_dir.join(FILE);
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(State::default()),
            Err(e) => return Err(Error::at(&path, e)),
        };
        toml::from_str(&text).map_err(|e| Error::at(&path, e))
    }

    pub fn save(&self, change_dir: &Path) -> Result<()> {
        let path = change_dir.join(FILE);
        let text = toml::to_string(self).map_err(|e| Error::at(&path, e))?;
        std::fs::write(&path, text).map_err(|e| Error::at(&path, e))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn state_roundtrip() {
        let dir = tempdir().unwrap();
        let mut s = State::default();
        s.approvals.insert(
            "brief".into(),
            Approval {
                sha256: sha256_hex(b"x"),
                at: 1796515200,
            },
        );
        s.verification = Some(Verification {
            command: "cargo test".into(),
            exit_code: 0,
            at: 1796515200,
            fingerprint: None,
        });
        s.save(dir.path()).unwrap();
        assert_eq!(State::load(dir.path()).unwrap(), s);
    }

    #[test]
    fn empty_state_serialises_to_nothing() {
        let dir = tempdir().unwrap();
        State::default().save(dir.path()).unwrap();
        let text = std::fs::read_to_string(dir.path().join("state.toml")).unwrap();
        assert_eq!(text.trim(), "");
    }

    #[test]
    fn load_missing_file_is_default() {
        let dir = tempdir().unwrap();
        assert_eq!(State::load(dir.path()).unwrap(), State::default());
    }

    #[test]
    fn load_corrupt_file_errors_with_path() {
        let dir = tempdir().unwrap();
        std::fs::write(dir.path().join("state.toml"), "not toml [").unwrap();
        let err = State::load(dir.path()).unwrap_err();
        assert!(err.to_string().contains("state.toml"), "{err}");
    }

    #[test]
    fn sha256_hex_known_value() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
