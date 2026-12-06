mod prompt;

use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "cister",
    version,
    about = "Drives code changes through six gated stages"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Create the cister/ folder in the current directory
    Init {
        /// Also install the skill into these coding agents (claude, hermes)
        #[arg(long, value_delimiter = ',')]
        harness: Vec<String>,
    },
    /// Start a new change (asks for the name in a terminal when omitted)
    New {
        /// Change name (lowercase letters, digits and '-')
        name: Option<String>,
    },
    /// Write brief.md by answering questions (terminal only)
    Brief {
        /// Change name (optional when only one change is open)
        name: Option<String>,
    },
    /// Write spec.md by answering questions (terminal only)
    Spec {
        /// Change name (optional when only one change is open)
        name: Option<String>,
    },
    /// Show the stage of a change and what to do now
    Next {
        /// Change name (optional when only one change is open)
        name: Option<String>,
    },
    /// Approve brief.md or spec.md once the human agrees
    Approve {
        /// Change name (optional when only one change is open)
        name: Option<String>,
    },
    /// Archive a finished change: keep its spec and move it to the dated archive
    Archive {
        /// Change name (optional when only one change is open)
        name: Option<String>,
    },
    /// Check every change for skipped gates (for CI)
    Validate,
    /// List open changes with their stage, then archived changes
    List,
    /// PreToolUse hook: reads the hook JSON on stdin, exits 2 to block an edit
    #[command(hide = true)]
    Guard,
    /// Run the test command and record the result in verify.md
    Verify {
        /// Change name (optional when only one change is open)
        name: Option<String>,
        /// The test command, after `--` (default: test_command in cister/config.toml)
        #[arg(last = true)]
        command: Vec<String>,
    },
}

fn project_root() -> Result<PathBuf, String> {
    let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
    cister::root::find_root(&cwd).ok_or_else(|| "not a cister project (run `cister init`)".into())
}

/// The change folder a wizard writes to; wizards refuse to run without a terminal.
fn wizard_change_dir(command: &str, name: Option<String>) -> Result<PathBuf, String> {
    if !prompt::is_terminal() {
        return Err(prompt::needs_terminal(command));
    }
    let root = project_root()?;
    let name = cister::change::resolve(&root, name.as_deref()).map_err(|e| e.to_string())?;
    Ok(root.join(cister::root::DIR).join("changes").join(name))
}

fn run(cli: Cli) -> Result<u8, String> {
    match cli.command {
        Command::Init { harness } => {
            let harnesses = harness
                .iter()
                .map(|h| h.parse::<cister::harness::Harness>())
                .collect::<Result<Vec<_>, String>>()?;
            let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
            cister::change::init(&cwd).map_err(|e| e.to_string())?;
            println!("initialized {}/", cister::root::DIR);
            for (h, name) in harnesses.iter().zip(&harness) {
                let notes = cister::harness::install(&cwd, *h).map_err(|e| e.to_string())?;
                println!("installed {name} skill at {}", h.skill_path());
                for note in notes {
                    println!("{note}");
                }
            }
        }
        Command::New { name } => {
            let root = project_root()?;
            let name = match name {
                Some(n) => n,
                None if prompt::is_terminal() => prompt::ask_name()?,
                None => return Err("a change name is required (cister new <name>)".into()),
            };
            let dir = cister::change::new_change(&root, &name).map_err(|e| e.to_string())?;
            println!("created {}", dir.display());
        }
        Command::Next { name } => {
            let root = project_root()?;
            if name.is_none() {
                let open = cister::change::open_changes(&root).map_err(|e| e.to_string())?;
                match open.len() {
                    0 => {
                        println!("No open change. Start one with `cister new <name>`.");
                        return Ok(0);
                    }
                    1 => {}
                    _ => {
                        println!(
                            "Open changes: {}. Run `cister next <name>`.",
                            open.join(", ")
                        );
                        return Ok(0);
                    }
                }
            }
            let name =
                cister::change::resolve(&root, name.as_deref()).map_err(|e| e.to_string())?;
            let dir = root.join(cister::root::DIR).join("changes").join(&name);
            let status = cister::stage::status(&dir).map_err(|e| e.to_string())?;
            print!("{}", cister::next::render(&name, &status));
        }
        Command::Brief { name } => {
            let dir = wizard_change_dir("brief", name)?;
            prompt::brief_wizard(&dir)?;
        }
        Command::Spec { name } => {
            let dir = wizard_change_dir("spec", name)?;
            prompt::spec_wizard(&dir)?;
        }
        Command::Approve { name } => {
            let root = project_root()?;
            let several = cister::change::open_changes(&root)
                .map_err(|e| e.to_string())?
                .len()
                > 1;
            let name = if name.is_none() && several && prompt::is_terminal() {
                match prompt::pick_for_approval(&root)? {
                    Some(n) => n,
                    None => {
                        println!("nothing approved");
                        return Ok(0);
                    }
                }
            } else {
                cister::change::resolve(&root, name.as_deref()).map_err(|e| e.to_string())?
            };
            let dir = root.join(cister::root::DIR).join("changes").join(&name);
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|e| e.to_string())?
                .as_secs();
            let file = cister::approve::approve(&dir, now).map_err(|e| e.to_string())?;
            println!("approved {file}");
        }
        Command::Archive { name } => {
            let root = project_root()?;
            let name =
                cister::change::resolve(&root, name.as_deref()).map_err(|e| e.to_string())?;
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|e| e.to_string())?
                .as_secs();
            let dest = cister::archive::archive(&root, &name, now).map_err(|e| e.to_string())?;
            let shown = dest.strip_prefix(&root).unwrap_or(&dest);
            println!("archived {name} to {}", shown.display());
        }
        Command::List => {
            let root = project_root()?;
            print!(
                "{}",
                cister::list::render(&root).map_err(|e| e.to_string())?
            );
        }
        Command::Validate => {
            let root = project_root()?;
            let problems = cister::validate::validate(&root).map_err(|e| e.to_string())?;
            if problems.is_empty() {
                println!("ok");
            } else {
                for p in &problems {
                    eprintln!("{p}");
                }
                return Ok(1);
            }
        }
        Command::Guard => {
            let mut input = String::new();
            if std::io::Read::read_to_string(&mut std::io::stdin(), &mut input).is_err() {
                return Ok(0);
            }
            if let cister::guard::Decision::Block(msg) = cister::guard::decide(&input) {
                eprintln!("{msg}");
                return Ok(2);
            }
        }
        Command::Verify { name, command } => {
            let root = project_root()?;
            let name =
                cister::change::resolve(&root, name.as_deref()).map_err(|e| e.to_string())?;
            let dir = root.join(cister::root::DIR).join("changes").join(&name);
            let command = if command.is_empty() {
                cister::config::test_command(&root)
                    .map_err(|e| e.to_string())?
                    .ok_or("no test command: pass `-- <command>` or set test_command in cister/config.toml")?
            } else {
                command
            };
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|e| e.to_string())?
                .as_secs();
            let code =
                cister::verify::verify(&root, &dir, &command, now).map_err(|e| e.to_string())?;
            if code != 0 {
                if let Ok(md) = std::fs::read_to_string(dir.join("verify.md")) {
                    if let Some(output) = captured_output(&md) {
                        eprint!("{output}");
                    }
                }
            }
            println!(
                "verify: exit code {code}, recorded in {}/changes/{name}/verify.md",
                cister::root::DIR
            );
            return Ok(u8::try_from(code).unwrap_or(1));
        }
    }
    Ok(0)
}

/// The command output recorded inside the fenced block of verify.md.
fn captured_output(md: &str) -> Option<&str> {
    let start = md.find("```text\n")? + "```text\n".len();
    let end = md.rfind("```")?;
    md.get(start..end)
}

fn main() -> ExitCode {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(e) => {
            let _ = e.print();
            // Exit 2 belongs to `guard`, so usage errors use 1.
            return ExitCode::from(u8::from(!matches!(
                e.kind(),
                clap::error::ErrorKind::DisplayHelp | clap::error::ErrorKind::DisplayVersion
            )));
        }
    };
    match run(cli) {
        Ok(code) => ExitCode::from(code),
        Err(msg) => {
            eprintln!("error: {msg}");
            ExitCode::from(1)
        }
    }
}
