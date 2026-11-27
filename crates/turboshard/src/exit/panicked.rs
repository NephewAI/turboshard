//! A panic as a failure.

use super::{Classified, Exit};

/// A panic, reported like any other failure.
#[derive(Debug, thiserror::Error)]
#[error("{message}")]
pub(super) struct Panicked {
    /// What the panic said and where.
    message: String,
}

impl Panicked {
    /// A panic that said this.
    pub(super) const fn new(message: String) -> Self {
        Self { message }
    }
}

impl Classified for Panicked {
    fn exit(&self) -> Exit {
        Exit::Other
    }
}
