//! cister: drives code changes through six gated stages.

pub mod approve;
pub mod archive;
pub mod artifact;
pub mod change;
pub mod config;
pub mod flow;
pub mod guard;
pub mod harness;
pub mod list;
pub mod next;
pub mod root;
pub mod stage;
pub mod state;
pub mod validate;
pub mod verify;
pub mod wizard;

use std::fmt;
use std::path::Path;

/// Error type for all cister operations.
#[derive(Debug)]
pub struct Error(String);

impl Error {
    pub fn msg(message: impl Into<String>) -> Self {
        Error(message.into())
    }

    /// Error about a file or directory; the message names the path.
    pub fn at(path: &Path, message: impl fmt::Display) -> Self {
        Error(format!("{}: {}", path.display(), message))
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;
