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
    Init,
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
}

fn project_root() -> Result<PathBuf, String> {
    let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
    cister::root::find_root(&cwd).ok_or_else(|| "not a cister project (run `cister init`)".into())
}

fn run(cli: Cli) -> Result<(), String> {
    match cli.command {
        Command::Init => {
            let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
            cister::change::init(&cwd).map_err(|e| e.to_string())?;
            println!("initialized {}/", cister::root::DIR);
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
    }
    Ok(())
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("error: {msg}");
            ExitCode::from(1)
        }
    }
}
