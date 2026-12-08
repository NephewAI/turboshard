//! This module holds the Node versions that a JavaScript action may name in
//! `runs.using`.

use std::str::FromStr;

/// A Node version that `runs.using` names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NodeRuntime {
    /// The `node20` runtime.
    Node20,
    /// The `node24` runtime.
    Node24,
}

/// A `runs.using` value that names no Node version that `run` can use.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{using}` isn't `node20` or `node24`")]
pub(crate) struct NodeRuntimeError {
    /// The value of `using` as written in the action.
    pub(crate) using: String,
}

impl FromStr for NodeRuntime {
    type Err = NodeRuntimeError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match text {
            "node20" => Ok(Self::Node20),
            "node24" => Ok(Self::Node24),
            other => Err(NodeRuntimeError {
                using: String::from(other),
            }),
        }
    }
}

#[cfg(test)]
mod runtime_tests;
