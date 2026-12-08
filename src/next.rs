//! `cister next`: tells the agent which stage a change is in and what to do.

use crate::flow;
use crate::stage::{Detail, Status};

/// Text printed by `cister next`: header, detail line, blank line, instructions.
pub fn render(name: &str, status: &Status) -> String {
    let line = match &status.detail {
        Detail::Missing(f) => format!("Missing: {f}"),
        Detail::Invalid(f, reasons) => format!("Invalid: {f}: {}", reasons.join("; ")),
        Detail::AwaitingApproval(f) => format!(
            "Waiting: {f} is valid but not approved (show it to the human; run `cister approve` once they agree)"
        ),
        Detail::Tasks { done, total } => format!("Tasks: {done}/{total} done"),
        Detail::NeedsVerify => "Run: cister verify -- <your test command> (or `cister verify` with test_command in cister/config.toml)".to_string(),
        Detail::Stale => {
            "Stale: code changed since the last verify; run it again".to_string()
        }
        Detail::Ready => "Ready: run `cister archive`".to_string(),
    };
    format!(
        "Change: {name} · stage {} of 6: {}\n{line}\n\n{}\n",
        status.stage.number(),
        status.stage.id(),
        flow::def(status.stage)
            .instructions
            .trim_end()
            .replace("<name>", name)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stage::Stage;

    fn line2(detail: Detail) -> String {
        let s = render(
            "c",
            &Status {
                stage: Stage::Plan,
                detail,
            },
        );
        s.lines().nth(1).unwrap().to_string()
    }

    #[test]
    fn render_awaiting_approval() {
        let s = render(
            "add-login",
            &Status {
                stage: Stage::Explore,
                detail: Detail::AwaitingApproval("brief.md"),
            },
        );
        assert!(s.starts_with(
            "Change: add-login · stage 1 of 6: explore\nWaiting: brief.md is valid but not approved (show it"
        ));
    }

    #[test]
    fn render_one_test_per_detail_variant() {
        assert_eq!(line2(Detail::Missing("tasks.md")), "Missing: tasks.md");
        assert_eq!(
            line2(Detail::Invalid("spec.md", vec!["a".into(), "b".into()])),
            "Invalid: spec.md: a; b"
        );
        assert_eq!(
            line2(Detail::AwaitingApproval("spec.md")),
            "Waiting: spec.md is valid but not approved (show it to the human; run `cister approve` once they agree)"
        );
        assert_eq!(
            line2(Detail::Tasks { done: 1, total: 3 }),
            "Tasks: 1/3 done"
        );
        assert_eq!(
            line2(Detail::NeedsVerify),
            "Run: cister verify -- <your test command> (or `cister verify` with test_command in cister/config.toml)"
        );
        assert_eq!(
            line2(Detail::Stale),
            "Stale: code changed since the last verify; run it again"
        );
        assert_eq!(line2(Detail::Ready), "Ready: run `cister archive`");
    }

    #[test]
    fn render_ends_with_instructions_and_one_newline() {
        let s = render(
            "c",
            &Status {
                stage: Stage::Plan,
                detail: Detail::Missing("tasks.md"),
            },
        );
        let body = flow::def(Stage::Plan)
            .instructions
            .trim_end()
            .replace("<name>", "c");
        assert!(s.contains("\n\n"));
        assert!(s.ends_with(&format!("{body}\n")));
        assert!(!s.ends_with("\n\n"));
    }

    #[test]
    fn render_substitutes_the_change_name() {
        for stage in [
            Stage::Explore,
            Stage::Specify,
            Stage::Plan,
            Stage::Implement,
            Stage::Archive,
        ] {
            let s = render(
                "agent-ux",
                &Status {
                    stage,
                    detail: Detail::Missing("x"),
                },
            );
            assert!(!s.contains("<name>"), "{stage:?}: {s}");
        }
        let s = render(
            "agent-ux",
            &Status {
                stage: Stage::Explore,
                detail: Detail::Missing("brief.md"),
            },
        );
        assert!(s.contains("cister/changes/agent-ux/brief.md"));
    }
}
