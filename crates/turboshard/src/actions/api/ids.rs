//! The names and numbers GitHub's API speaks in, each its own type.

mod address;

pub use address::{ApiUrl, ApiUrlError};

/// How many of the newest matching runs a listing needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewestRuns(pub u8);

#[cfg(test)]
mod tests;
