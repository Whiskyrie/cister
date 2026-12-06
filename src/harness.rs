//! Installs the cister skill into coding agents and registers the guard hook.

use crate::{flow, Error, Result};
use serde_json::{json, Map, Value};
use std::fs;
use std::path::Path;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Harness {
    Claude,
    Hermes,
}

impl FromStr for Harness {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, String> {
        match s {
            "claude" => Ok(Harness::Claude),
            "hermes" => Ok(Harness::Hermes),
            other => Err(format!(
                "unknown harness \"{other}\" (accepted: claude, hermes)"
            )),
        }
    }
}

impl Harness {
    pub fn skill_path(&self) -> &'static str {
        match self {
            Harness::Claude => ".claude/skills/cister/SKILL.md",
            Harness::Hermes => ".hermes/skills/cister/SKILL.md",
        }
    }

    /// Whether the harness can run `cister guard` as a hook.
    pub fn enforces_guard(&self) -> bool {
        matches!(self, Harness::Claude)
    }
}

const HERMES_NOTE: &str = "Hermes: trust this repository so the skill loads (`hermes skills trust`); gates are advisory on Hermes";
const GUARD_COMMAND: &str = "cister guard";

/// Install the skill (and, for Claude, the guard hook); returns notes to print.
pub fn install(root: &Path, harness: Harness) -> Result<Vec<String>> {
    let skill = root.join(harness.skill_path());
    let dir = skill.parent().expect("skill path has a parent");
    fs::create_dir_all(dir).map_err(|e| Error::at(dir, e))?;
    fs::write(&skill, flow::SKILL).map_err(|e| Error::at(&skill, e))?;
    match harness {
        Harness::Claude => {
            register_guard(&root.join(".claude/settings.json"))?;
            Ok(Vec::new())
        }
        Harness::Hermes => Ok(vec![HERMES_NOTE.to_string()]),
    }
}

fn has_guard(entry: &Value) -> bool {
    entry["hooks"].as_array().is_some_and(|hooks| {
        hooks
            .iter()
            .any(|h| h["command"].as_str() == Some(GUARD_COMMAND))
    })
}

/// Merge the guard hook into settings.json, keeping everything else.
fn register_guard(path: &Path) -> Result<()> {
    let mut settings = match fs::read_to_string(path) {
        Ok(text) => serde_json::from_str::<Value>(&text).map_err(|e| Error::at(path, e))?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Value::Object(Map::new()),
        Err(e) => return Err(Error::at(path, e)),
    };
    let top = settings
        .as_object_mut()
        .ok_or_else(|| Error::at(path, "expected a JSON object at the top level"))?;
    let hooks = top
        .entry("hooks")
        .or_insert_with(|| Value::Object(Map::new()))
        .as_object_mut()
        .ok_or_else(|| Error::at(path, "\"hooks\" must be an object"))?;
    let pre = hooks
        .entry("PreToolUse")
        .or_insert_with(|| Value::Array(Vec::new()))
        .as_array_mut()
        .ok_or_else(|| Error::at(path, "\"hooks.PreToolUse\" must be an array"))?;
    if pre.iter().any(has_guard) {
        return Ok(());
    }
    pre.push(json!({
        "matcher": "Edit|Write",
        "hooks": [{ "type": "command", "command": GUARD_COMMAND }]
    }));
    let mut out = serde_json::to_string_pretty(&settings).map_err(|e| Error::at(path, e))?;
    out.push('\n');
    let dir = path.parent().expect("settings path has a parent");
    fs::create_dir_all(dir).map_err(|e| Error::at(dir, e))?;
    fs::write(path, out).map_err(|e| Error::at(path, e))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};
    use std::fs;

    fn settings(root: &Path) -> Value {
        let text = fs::read_to_string(root.join(".claude/settings.json")).unwrap();
        serde_json::from_str(&text).unwrap()
    }

    #[test]
    fn claude_install_writes_skill_and_hook() {
        let tmp = tempfile::tempdir().unwrap();
        let notes = install(tmp.path(), Harness::Claude).unwrap();
        assert!(notes.is_empty());
        let skill = fs::read_to_string(tmp.path().join(".claude/skills/cister/SKILL.md")).unwrap();
        assert_eq!(skill, crate::flow::SKILL);
        assert_eq!(
            settings(tmp.path())["hooks"]["PreToolUse"],
            json!([{ "matcher": "Edit|Write", "hooks": [{ "type": "command", "command": "cister guard" }] }])
        );
    }

    #[test]
    fn claude_install_twice_keeps_one_hook_entry() {
        let tmp = tempfile::tempdir().unwrap();
        install(tmp.path(), Harness::Claude).unwrap();
        install(tmp.path(), Harness::Claude).unwrap();
        assert_eq!(
            settings(tmp.path())["hooks"]["PreToolUse"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
    }

    #[test]
    fn claude_install_preserves_existing_settings() {
        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir_all(tmp.path().join(".claude")).unwrap();
        fs::write(
            tmp.path().join(".claude/settings.json"),
            r#"{"permissions":{"allow":["Bash(ls)"]},"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[]}]}}"#,
        )
        .unwrap();
        install(tmp.path(), Harness::Claude).unwrap();
        let s = settings(tmp.path());
        assert_eq!(s["permissions"], json!({"allow":["Bash(ls)"]}));
        let entries = s["hooks"]["PreToolUse"].as_array().unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0]["matcher"], "Bash");
        assert_eq!(entries[1]["hooks"][0]["command"], "cister guard");
    }

    #[test]
    fn claude_install_with_invalid_settings_errors_and_leaves_file_untouched() {
        let cases = [
            "{ not json",
            "[1,2]",
            r#"{"hooks":[]}"#,
            r#"{"hooks":{"PreToolUse":{}}}"#,
        ];
        for bad in cases {
            let tmp = tempfile::tempdir().unwrap();
            fs::create_dir_all(tmp.path().join(".claude")).unwrap();
            let path = tmp.path().join(".claude/settings.json");
            fs::write(&path, bad).unwrap();
            let err = install(tmp.path(), Harness::Claude).unwrap_err();
            assert!(err.to_string().contains("settings.json"), "{err}");
            assert_eq!(fs::read_to_string(&path).unwrap(), bad);
        }
    }

    #[test]
    fn hermes_install_writes_skill_and_returns_trust_note() {
        let tmp = tempfile::tempdir().unwrap();
        let notes = install(tmp.path(), Harness::Hermes).unwrap();
        assert_eq!(
            notes,
            ["Hermes: trust this repository so the skill loads (`hermes skills trust`); gates are advisory on Hermes"]
        );
        let skill = fs::read_to_string(tmp.path().join(".hermes/skills/cister/SKILL.md")).unwrap();
        assert_eq!(skill, crate::flow::SKILL);
    }

    #[test]
    fn hermes_install_does_not_touch_claude_settings() {
        let tmp = tempfile::tempdir().unwrap();
        install(tmp.path(), Harness::Hermes).unwrap();
        assert!(!tmp.path().join(".claude").exists());
    }

    #[test]
    fn skill_text_forbids_running_approve() {
        assert!(crate::flow::SKILL.contains("cister approve"));
        assert!(crate::flow::SKILL.contains("never"));
        assert!(crate::flow::SKILL.contains("name: cister"));
    }

    #[test]
    fn harness_parses_and_reports_paths() {
        assert_eq!("claude".parse::<Harness>().unwrap(), Harness::Claude);
        assert_eq!("hermes".parse::<Harness>().unwrap(), Harness::Hermes);
        assert!("bogus".parse::<Harness>().is_err());
        assert!(Harness::Claude.enforces_guard());
        assert!(!Harness::Hermes.enforces_guard());
    }
}
