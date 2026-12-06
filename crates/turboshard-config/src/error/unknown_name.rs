//! A name in the config that points at nothing, and what it should have named.

use std::fmt;
use std::sync::Arc;

use itertools::Itertools as _;
use miette::{Diagnostic, NamedSource, SourceSpan};

use crate::misspelt_name::MisspeltName;

/// What a name in the config should have named.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum NameKind {
    /// A capability.
    Capability,
    /// A pool.
    Pool,
    /// An overlay.
    Overlay,
}

impl fmt::Display for NameKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Capability => "capability",
            Self::Pool => "pool",
            Self::Overlay => "overlay",
        })
    }
}

impl NameKind {
    /// What to change for a name of this kind that points at nothing.
    pub(crate) fn describe_fix(
        self,
        name: &str,
        near: Option<&str>,
        known: &[String],
    ) -> String {
        let guess = MisspeltName::lead_in(near);
        let known = known.iter().join(", ");
        match self {
            Self::Capability => format!(
                "{guess}Known capabilities: {known}; \
                 to add `{name}`, define it under `capabilities`"
            ),
            Self::Pool => format!("{guess}Pools: {known}"),
            Self::Overlay => format!(
                "{guess}Overlays: {known}; \
                 to add `{name}`, define it under `overlays`"
            ),
        }
    }
}

/// A name in the config that points at nothing.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Diagnostic)]
#[error("unknown {kind} `{name}` {used_in}")]
pub struct UnknownNameError {
    /// What it should have named.
    pub kind: NameKind,
    /// The name.
    pub name: String,
    /// Where in the config it was used, such as "in profile `ci`".
    pub used_in: String,
    /// The config file.
    #[source_code]
    pub src: NamedSource<Arc<str>>,
    /// Where it is written.
    #[label("not a {kind}")]
    pub at: SourceSpan,
    /// The closest known name, the names there are, and how to add it.
    #[help]
    pub help: String,
}
