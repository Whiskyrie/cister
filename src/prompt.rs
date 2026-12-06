//! Interactive prompts (terminal only). They collect answers and hand them to the
//! library; the text written to disk comes from `cister::wizard`.

use cister::wizard::{append_spec, render_brief, render_spec, Requirement, Scenario};
use inquire::validator::Validation;
use inquire::{required, Confirm, Select, Text};
use std::fs;
use std::io::IsTerminal;
use std::path::Path;

type Res<T> = Result<T, String>;

const NEED_ANSWER: &str = "An answer is required";

pub fn is_terminal() -> bool {
    std::io::stdin().is_terminal()
}

/// Error for a wizard run without a terminal.
pub fn needs_terminal(command: &str) -> String {
    format!("{command} is interactive and needs a terminal; write the file directly")
}

fn ask(message: &str) -> Res<String> {
    Text::new(message)
        .with_validator(required!(NEED_ANSWER))
        .prompt()
        .map(|s| s.trim().to_string())
        .map_err(|e| e.to_string())
}

fn yes(message: &str) -> Res<bool> {
    Confirm::new(message)
        .with_default(false)
        .prompt()
        .map_err(|e| e.to_string())
}

fn approved(change_dir: &Path, key: &str) -> bool {
    cister::state::State::load(change_dir)
        .map(|s| s.approvals.contains_key(key))
        .unwrap_or(false)
}

/// What to do with an existing file. Returns `None` for cancel.
fn existing_choice(
    file: &str,
    change_dir: &Path,
    key: &str,
    options: Vec<&'static str>,
) -> Res<Option<&'static str>> {
    if approved(change_dir, key) {
        println!("{file} is approved; changing it drops its approval.");
    }
    let choice = Select::new(&format!("{file} already exists. What now?"), options)
        .prompt()
        .map_err(|e| e.to_string())?;
    Ok((choice != "cancel").then_some(choice))
}

/// `cister spec`: asks for requirements and scenarios and writes spec.md.
pub fn spec_wizard(change_dir: &Path) -> Res<()> {
    let path = change_dir.join("spec.md");
    let mode = if path.exists() {
        match existing_choice(
            "spec.md",
            change_dir,
            "spec",
            vec!["append", "start over", "cancel"],
        )? {
            Some(m) => m,
            None => return Ok(()),
        }
    } else {
        "start over"
    };
    let mut reqs = Vec::new();
    loop {
        let name = ask("Requirement name:")?;
        let sentence = ask("What must the system do? (one sentence)")?;
        let mut scenarios = Vec::new();
        loop {
            scenarios.push(Scenario {
                name: ask("Scenario name:")?,
                given: ask("Given")?,
                when: ask("When")?,
                then: ask("Then")?,
            });
            if !yes("Another scenario for this requirement?")? {
                break;
            }
        }
        reqs.push(Requirement {
            name,
            sentence,
            scenarios,
        });
        if !yes("Another requirement?")? {
            break;
        }
    }
    let text = if mode == "append" {
        let old = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        append_spec(&old, &reqs)
    } else {
        render_spec(&reqs)
    };
    fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
    println!("wrote {}", path.display());
    Ok(())
}

/// `cister brief`: asks for What, Why and Approach and writes brief.md.
pub fn brief_wizard(change_dir: &Path) -> Res<()> {
    let path = change_dir.join("brief.md");
    if path.exists()
        && existing_choice("brief.md", change_dir, "brief", vec!["overwrite", "cancel"])?.is_none()
    {
        return Ok(());
    }
    let what = ask("What is the change? (as you would describe it)")?;
    let why = ask("Why? (the problem or need behind it)")?;
    let approach = ask("Approach? (how, and the main trade-off)")?;
    fs::write(&path, render_brief(&what, &why, &approach))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    println!("wrote {}", path.display());
    Ok(())
}

/// Picks the change to approve among those waiting; `None` when the human declines.
pub fn pick_for_approval(root: &Path) -> Res<Option<String>> {
    let waiting = cister::wizard::awaiting(root).map_err(|e| e.to_string())?;
    let (name, file) = match waiting.len() {
        0 => return Err("nothing is waiting for approval".into()),
        1 => waiting.into_iter().next().unwrap_or_default(),
        _ => {
            let labels: Vec<String> = waiting.iter().map(|(n, f)| format!("{n}  ({f})")).collect();
            let chosen = Select::new("Which change do you approve?", labels.clone())
                .prompt()
                .map_err(|e| e.to_string())?;
            let i = labels.iter().position(|l| *l == chosen).unwrap_or(0);
            waiting[i].clone()
        }
    };
    let path = root
        .join(cister::root::DIR)
        .join("changes")
        .join(&name)
        .join(file);
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    println!("--- {name}/{file} ---\n{}\n---", text.trim_end());
    Ok(yes(&format!("Approve {file} of {name}?"))?.then_some(name))
}

/// Asks for a change name until it is valid.
pub fn ask_name() -> Res<String> {
    Text::new("Change name:")
        .with_validator(|s: &str| {
            Ok(if cister::change::valid_name(s.trim()) {
                Validation::Valid
            } else {
                Validation::Invalid(
                    "use lowercase letters, digits and '-', starting with a letter or digit (not 'archive')"
                        .into(),
                )
            })
        })
        .prompt()
        .map(|s| s.trim().to_string())
        .map_err(|e| e.to_string())
}
