//! The Node versions a JavaScript action may name in `runs.using`.

use std::str::FromStr;

use crate::environment::Reason;

/// A Node version `runs.using` names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NodeRuntime {
    /// `node20`.
    Node20,
    /// `node24`.
    Node24,
}

/// A `runs.using` that names no Node version `run` can use.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{using}` isn't `node20` or `node24`")]
pub(crate) struct RuntimeError {
    /// What `using` said.
    pub(crate) using: Reason,
}

impl FromStr for NodeRuntime {
    type Err = RuntimeError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match text {
            "node20" => Ok(Self::Node20),
            "node24" => Ok(Self::Node24),
            other => Err(RuntimeError {
                using: Reason::from(other),
            }),
        }
    }
}

#[cfg(test)]
mod tests;
