//! The six stages as data: artifact, approval need and embedded instructions.

use crate::stage::Stage;

pub struct StageDef {
    pub stage: Stage,
    pub artifact: Option<&'static str>,
    pub needs_approval: bool,
    pub instructions: &'static str,
}

/// Skill text installed into each coding agent.
pub const SKILL: &str = include_str!("../flow/skill.md");

pub static STAGES: [StageDef; 6] = [
    StageDef {
        stage: Stage::Explore,
        artifact: Some("brief.md"),
        needs_approval: true,
        instructions: include_str!("../flow/explore.md"),
    },
    StageDef {
        stage: Stage::Specify,
        artifact: Some("spec.md"),
        needs_approval: true,
        instructions: include_str!("../flow/specify.md"),
    },
    StageDef {
        stage: Stage::Plan,
        artifact: Some("tasks.md"),
        needs_approval: false,
        instructions: include_str!("../flow/plan.md"),
    },
    StageDef {
        stage: Stage::Implement,
        artifact: None,
        needs_approval: false,
        instructions: include_str!("../flow/implement.md"),
    },
    StageDef {
        stage: Stage::Verify,
        artifact: Some("verify.md"),
        needs_approval: false,
        instructions: include_str!("../flow/verify.md"),
    },
    StageDef {
        stage: Stage::Archive,
        artifact: Some("aar.md"),
        needs_approval: false,
        instructions: include_str!("../flow/archive.md"),
    },
];

pub fn def(stage: Stage) -> &'static StageDef {
    &STAGES[stage as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_stage_has_nonempty_instructions() {
        for d in &STAGES {
            assert!(!d.instructions.trim().is_empty(), "{:?}", d.stage);
            assert!(d.instructions.lines().count() <= 25, "{:?}", d.stage);
        }
    }

    #[test]
    fn stages_are_in_order_and_only_brief_and_spec_need_approval() {
        for (i, d) in STAGES.iter().enumerate() {
            assert_eq!(d.stage as usize, i);
            assert_eq!(def(d.stage).stage, d.stage);
        }
        let approvals: Vec<&str> = STAGES
            .iter()
            .filter(|d| d.needs_approval)
            .map(|d| d.stage.id())
            .collect();
        assert_eq!(approvals, ["explore", "specify"]);
        let artifacts: Vec<Option<&str>> = STAGES.iter().map(|d| d.artifact).collect();
        assert_eq!(
            artifacts,
            [
                Some("brief.md"),
                Some("spec.md"),
                Some("tasks.md"),
                None,
                Some("verify.md"),
                Some("aar.md")
            ]
        );
    }

    #[test]
    fn skeletons_in_instructions_have_the_required_headings() {
        let text = |s| def(s).instructions;
        for h in ["## What", "## Why", "## Approach"] {
            assert!(text(Stage::Explore).contains(h), "{h}");
        }
        assert!(text(Stage::Specify).contains("## Requirement:"));
        assert!(text(Stage::Specify).contains("### Scenario:"));
        assert!(text(Stage::Plan).contains("- [ ]"));
        for h in ["## Expected", "## Actual", "## Why", "## Next"] {
            assert!(text(Stage::Archive).contains(h), "{h}");
        }
        assert!(text(Stage::Explore).contains("cister/lessons.md"));
    }

    #[test]
    fn approval_texts_say_approve_after_agreement() {
        for body in [
            def(Stage::Explore).instructions,
            def(Stage::Specify).instructions,
            SKILL,
        ] {
            assert!(body.contains("cister approve"), "{body}");
            assert!(body.contains("agree"), "{body}");
            assert!(
                !body.to_lowercase().contains("never run `cister approve`"),
                "{body}"
            );
            assert!(!body.contains("must never run"), "{body}");
        }
    }
}
