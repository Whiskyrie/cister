use clap::{Parser, Subcommand};
use std::io::IsTerminal;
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
    /// Start a new change
    New {
        /// Change name (lowercase letters, digits and '-')
        name: String,
    },
    /// Show the stage of a change and what to do now
    Next {
        /// Change name (optional when only one change is open)
        name: Option<String>,
    },
    /// Approve brief.md or spec.md (humans only, needs a terminal)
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
    /// PreToolUse hook: reads the hook JSON on stdin, exits 2 to block an edit
    Guard,
    /// Run the test command and record the result in verify.md
    Verify {
        /// Change name (optional when only one change is open)
        name: Option<String>,
        /// The test command, after `--`
        #[arg(last = true, required = true)]
        command: Vec<String>,
    },
}

fn project_root() -> Result<PathBuf, String> {
    let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
    cister::root::find_root(&cwd).ok_or_else(|| "not a cister project (run `cister init`)".into())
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
            let dir = cister::change::new_change(&root, &name).map_err(|e| e.to_string())?;
            println!("created {}", dir.display());
        }
        Command::Next { name } => {
            let root = project_root()?;
            let name =
                cister::change::resolve(&root, name.as_deref()).map_err(|e| e.to_string())?;
            let dir = root.join(cister::root::DIR).join("changes").join(&name);
            let status = cister::stage::status(&dir).map_err(|e| e.to_string())?;
            print!("{}", cister::next::render(&name, &status));
        }
        Command::Approve { name } => {
            let root = project_root()?;
            let name =
                cister::change::resolve(&root, name.as_deref()).map_err(|e| e.to_string())?;
            if !std::io::stdin().is_terminal() {
                return Err("approve must be run by a human in a terminal".into());
            }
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
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|e| e.to_string())?
                .as_secs();
            let code =
                cister::verify::verify(&root, &dir, &command, now).map_err(|e| e.to_string())?;
            println!(
                "verify: exit code {code}, recorded in {}/changes/{name}/verify.md",
                cister::root::DIR
            );
            return Ok(u8::try_from(code).unwrap_or(1));
        }
    }
    Ok(0)
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(code) => ExitCode::from(code),
        Err(msg) => {
            eprintln!("error: {msg}");
            ExitCode::from(1)
        }
    }
}
