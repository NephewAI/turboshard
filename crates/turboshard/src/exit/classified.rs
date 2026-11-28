//! Errors that decide the exit code.

use std::fmt;

use bolero_generator::TypeGenerator;

use super::Exit;
use crate::actions::protocol::{Column, Line, SourcePath};

/// Where in a file an error comes from.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct Location {
    /// The file.
    pub file: SourcePath,
    /// The line.
    pub line: Line,
    /// The column.
    pub column: Column,
}

impl fmt::Display for Location {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { file, line, column } = self;
        write!(f, "{file}:{line}:{column}")
    }
}

/// An error type that decides the exit code, and may know its file and line.
pub trait Classified: std::error::Error + Send + Sync + 'static {
    /// The code a failure holding this error exits with.
    fn exit(&self) -> Exit;

    /// Where in a file the error comes from, if it comes from one.
    fn location(&self) -> Option<Location> {
        None
    }
}
