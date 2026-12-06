//! Pure validity checks for the three change artifacts.
//! Each `check_*` returns readable reasons; an empty list means valid.

/// Lines with trailing whitespace and `\r` removed, each tagged with
/// whether it is inside (or is a marker of) a code fence.
fn lines_with_fence(text: &str) -> Vec<(&str, bool)> {
    let mut in_fence = false;
    let mut out = Vec::new();
    for raw in text.lines() {
        let line = raw.trim_end();
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            out.push((line, true));
        } else {
            out.push((line, in_fence));
        }
    }
    out
}

fn is_heading(line: &str, fenced: bool) -> bool {
    !fenced && line.starts_with('#')
}

fn section_name(line: &str, prefix: &str) -> bool {
    line.strip_prefix(prefix)
        .is_some_and(|rest| !rest.trim().is_empty())
}

pub fn check_brief(text: &str) -> Vec<String> {
    let lines = lines_with_fence(text);
    let mut reasons = Vec::new();
    for heading in ["## What", "## Why", "## Approach"] {
        let Some(start) = lines
            .iter()
            .position(|&(l, fenced)| !fenced && l == heading)
        else {
            reasons.push(format!("missing section \"{heading}\""));
            continue;
        };
        let filled = lines[start + 1..]
            .iter()
            .take_while(|&&(l, fenced)| !is_heading(l, fenced))
            .any(|&(l, _)| !l.trim().is_empty());
        if !filled {
            reasons.push(format!("section \"{heading}\" is empty"));
        }
    }
    reasons
}

pub fn check_spec(text: &str) -> Vec<String> {
    let mut reasons = Vec::new();
    let mut current: Option<(String, bool)> = None;
    let mut any = false;
    let finish = |cur: Option<(String, bool)>, reasons: &mut Vec<String>| {
        if let Some((name, has)) = cur {
            if !has {
                reasons.push(format!("requirement \"{name}\" has no \"### Scenario:\""));
            }
        }
    };
    for (line, fenced) in lines_with_fence(text) {
        if fenced {
            continue;
        }
        if section_name(line, "## Requirement:") {
            finish(current.take(), &mut reasons);
            any = true;
            let name = line["## Requirement:".len()..].trim().to_string();
            current = Some((name, false));
        } else if line.starts_with("## ") || line == "##" {
            finish(current.take(), &mut reasons);
        } else if section_name(line, "### Scenario:") {
            if let Some((_, has)) = current.as_mut() {
                *has = true;
            }
        }
    }
    finish(current.take(), &mut reasons);
    if !any {
        reasons.push("no \"## Requirement:\" heading".to_string());
    }
    reasons
}

fn checkbox(line: &str) -> Option<bool> {
    if line.starts_with("- [ ]") {
        Some(false)
    } else if line.starts_with("- [x]") || line.starts_with("- [X]") {
        Some(true)
    } else {
        None
    }
}

/// Returns (done, total) checkbox tasks outside code fences.
pub fn task_counts(text: &str) -> (usize, usize) {
    let mut done = 0;
    let mut total = 0;
    for (line, fenced) in lines_with_fence(text) {
        if fenced {
            continue;
        }
        if let Some(d) = checkbox(line) {
            total += 1;
            if d {
                done += 1;
            }
        }
    }
    (done, total)
}

pub fn check_tasks(text: &str) -> Vec<String> {
    if task_counts(text).1 == 0 {
        vec!["no checkbox task (\"- [ ]\" or \"- [x]\")".to_string()]
    } else {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brief_valid_with_three_filled_sections() {
        let t = "## What\nx\n\n## Why\ny\n## Approach\nz\n";
        assert!(check_brief(t).is_empty());
    }

    #[test]
    fn brief_reports_each_missing_or_empty_section() {
        let t = "## What\nx\n## Approach\n\n";
        let r = check_brief(t);
        assert_eq!(r.len(), 2, "{r:?}");
        assert!(r.iter().any(|s| s.contains("## Why")));
        assert!(r.iter().any(|s| s.contains("## Approach")));
    }

    #[test]
    fn spec_requires_scenario_under_requirement() {
        let bad = "## Requirement: A\ntext\n";
        assert_eq!(check_spec(bad).len(), 1);
        let ok = "## Requirement: A\n### Scenario: s\n";
        assert!(check_spec(ok).is_empty());
        assert!(!check_spec("").is_empty());
        let split = "## Requirement: A\n## Other\n### Scenario: s\n";
        assert!(!check_spec(split).is_empty());
    }

    #[test]
    fn tasks_counts_done_and_total() {
        assert_eq!(task_counts("- [x] a\n- [ ] b\n- [X] c"), (2, 3));
        assert!(check_tasks("- [x] a\n").is_empty());
    }

    #[test]
    fn tasks_ignores_checkboxes_inside_code_fence() {
        let t = "```\n- [ ] a\n- [x] b\n```\n";
        assert_eq!(task_counts(t), (0, 0));
        assert!(!check_tasks(t).is_empty());
    }

    #[test]
    fn crlf_line_endings_are_accepted() {
        let b = "## What\r\nx\r\n## Why\r\ny\r\n## Approach\r\nz\r\n";
        let s = "## Requirement: A\r\n### Scenario: s\r\n";
        let t = "- [ ] a\r\n- [x] b\r\n";
        assert!(check_brief(b).is_empty());
        assert!(check_spec(s).is_empty());
        assert!(check_tasks(t).is_empty());
        assert_eq!(task_counts(t), (1, 2));
    }
}
