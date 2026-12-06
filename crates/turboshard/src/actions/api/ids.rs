//! The names and numbers GitHub's API speaks in, each its own type.

mod address;

pub use address::{ApiUrl, ApiUrlError};

/// A workflow file's path in its repository, like `.github/workflows/ci.yml`.
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WorkflowPath(pub String);

/// How many of the newest matching runs a listing needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewestRuns(pub u8);

#[cfg(test)]
mod tests;
