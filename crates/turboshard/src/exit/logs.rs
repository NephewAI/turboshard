//! Whether tracing is installed to raise the annotation.

use crate::environment::Host;

/// Whether tracing is installed to raise the annotation, or the report must.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Logs {
    /// A subscriber is installed and annotates on GitHub.
    Installed,
    /// Nothing is installed yet; annotate on this host.
    Absent(Host),
}

impl Logs {
    /// Whether a global subscriber is set now, and the host if not.
    #[must_use]
    pub fn now() -> Self {
        if tracing::dispatcher::has_been_set() {
            Self::Installed
        } else {
            Self::Absent(Host::of_process())
        }
    }
}
