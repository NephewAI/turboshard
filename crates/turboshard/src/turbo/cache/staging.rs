//! The directory values are staged in.

use std::path::PathBuf;

/// A directory the values are staged in before turbo packs and uploads them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Staging(pub PathBuf);
