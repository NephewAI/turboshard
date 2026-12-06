//! The names and numbers GitHub's API speaks in, each its own type.

use std::fmt;

mod address;

pub use address::{ApiUrl, ApiUrlError};

/// A workflow file's path in its repository, like `.github/workflows/ci.yml`.
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WorkflowPath(pub String);

/// A token GitHub accepts as a bearer; it never prints.
#[derive(Clone, PartialEq, Eq)]
pub struct ApiToken(pub String);

impl fmt::Debug for ApiToken {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("ApiToken(..)")
    }
}

/// How many of the newest matching runs a listing needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewestRuns(pub u8);

#[cfg(test)]
mod tests;
