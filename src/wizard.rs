//! Text written by the interactive wizards, and the changes waiting for approval.
//! The prompts themselves live in the binary; everything here is plain and testable.

use crate::root::DIR;
use crate::stage::{status, Detail, Stage};
use crate::Result;
use std::path::Path;

/// One `## Requirement:` block as the spec wizard collects it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Requirement {
    pub name: String,
    pub sentence: String,
    pub scenarios: Vec<Scenario>,
}

/// One `### Scenario:` block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scenario {
    pub name: String,
    pub given: String,
    pub when: String,
    pub then: String,
}

/// `spec.md` text for the given requirements, blocks separated by one blank line.
pub fn render_spec(reqs: &[Requirement]) -> String {
    let mut blocks = Vec::new();
    for r in reqs {
        blocks.push(format!("## Requirement: {}\n{}\n", r.name, r.sentence));
        for s in &r.scenarios {
            blocks.push(format!(
                "### Scenario: {}\n- Given {}\n- When {}\n- Then {}\n",
                s.name, s.given, s.when, s.then
            ));
        }
    }
    blocks.join("\n")
}

/// The existing spec followed by the new requirements, after one blank line.
pub fn append_spec(existing: &str, reqs: &[Requirement]) -> String {
    format!("{}\n\n{}", existing.trim_end(), render_spec(reqs))
}

/// `brief.md` text with the three required sections.
pub fn render_brief(what: &str, why: &str, approach: &str) -> String {
    format!("## What\n{what}\n\n## Why\n{why}\n\n## Approach\n{approach}\n")
}

/// Open changes waiting for approval, with the file that waits (`brief.md` or `spec.md`).
pub fn awaiting(root: &Path) -> Result<Vec<(String, &'static str)>> {
    let mut out = Vec::new();
    for name in crate::change::open_changes(root)? {
        let st = status(&root.join(DIR).join("changes").join(&name))?;
        if let (Stage::Explore | Stage::Specify, Detail::AwaitingApproval(file)) =
            (st.stage, st.detail)
        {
            out.push((name, file));
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn login() -> Requirement {
        Requirement {
            name: "Login".into(),
            sentence: "The app has a login form.".into(),
            scenarios: vec![Scenario {
                name: "Valid login".into(),
                given: "a registered user".into(),
                when: "they submit valid credentials".into(),
                then: "they see the dashboard".into(),
            }],
        }
    }

    #[test]
    fn render_spec_one_requirement_matches_spec() {
        assert_eq!(
            render_spec(&[login()]),
            "## Requirement: Login\nThe app has a login form.\n\n### Scenario: Valid login\n- Given a registered user\n- When they submit valid credentials\n- Then they see the dashboard\n"
        );
    }

    #[test]
    fn render_spec_keeps_order_with_blank_lines() {
        let mut second = login();
        second.name = "Logout".into();
        let mut first = login();
        first.scenarios.push(Scenario {
            name: "Bad password".into(),
            given: "g".into(),
            when: "w".into(),
            then: "t".into(),
        });
        let text = render_spec(&[first, second]);
        let login_at = text.find("## Requirement: Login").unwrap();
        let bad_at = text.find("### Scenario: Bad password").unwrap();
        let logout_at = text.find("## Requirement: Logout").unwrap();
        assert!(login_at < bad_at && bad_at < logout_at, "{text}");
        assert!(
            text.contains("dashboard\n\n### Scenario: Bad password"),
            "{text}"
        );
        assert!(
            text.contains("- Then t\n\n## Requirement: Logout"),
            "{text}"
        );
        assert!(!text.contains("\n\n\n"), "{text}");
    }

    #[test]
    fn rendered_spec_passes_check_spec() {
        assert!(crate::artifact::check_spec(&render_spec(&[login()])).is_empty());
    }

    #[test]
    fn append_spec_keeps_old_content_after_one_blank_line() {
        let old = "## Requirement: Old\nx\n\n### Scenario: s\n- Given a\n";
        let text = append_spec(old, &[login()]);
        assert!(text.starts_with(old), "{text}");
        assert!(
            text.contains("- Given a\n\n## Requirement: Login"),
            "{text}"
        );
        let no_newline = append_spec(old.trim_end(), &[login()]);
        assert_eq!(no_newline, text);
    }

    #[test]
    fn render_brief_matches_spec() {
        assert_eq!(
            render_brief("x", "y", "z"),
            "## What\nx\n\n## Why\ny\n\n## Approach\nz\n"
        );
    }

    #[test]
    fn rendered_brief_passes_check_brief() {
        assert!(crate::artifact::check_brief(&render_brief("x", "y", "z")).is_empty());
    }

    fn project() -> tempfile::TempDir {
        let tmp = tempfile::tempdir().unwrap();
        crate::change::init(tmp.path()).unwrap();
        tmp
    }

    #[test]
    fn awaiting_lists_only_changes_waiting_with_their_file() {
        let tmp = project();
        let a = crate::change::new_change(tmp.path(), "a").unwrap();
        let b = crate::change::new_change(tmp.path(), "b").unwrap();
        crate::change::new_change(tmp.path(), "c").unwrap();
        std::fs::write(a.join("brief.md"), render_brief("x", "y", "z")).unwrap();
        std::fs::write(b.join("brief.md"), render_brief("x", "y", "z")).unwrap();
        crate::approve::approve(&b, 1).unwrap();
        std::fs::write(b.join("spec.md"), render_spec(&[login()])).unwrap();
        assert_eq!(
            awaiting(tmp.path()).unwrap(),
            vec![("a".to_string(), "brief.md"), ("b".to_string(), "spec.md")]
        );
    }

    #[test]
    fn awaiting_is_empty_when_nothing_waits() {
        let tmp = project();
        crate::change::new_change(tmp.path(), "a").unwrap();
        assert!(awaiting(tmp.path()).unwrap().is_empty());
    }
}
