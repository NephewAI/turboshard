//! The diagnostic for a name in the config that points at nothing, and the kind
//! of thing it should have named.

use std::fmt;
use std::sync::Arc;

use miette::{Diagnostic, NamedSource, SourceSpan};

use crate::error::misspelt::MisspeltName;

/// # Name Kind
///
/// The kind of definition that a name in the config should refer to.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    bolero_generator::TypeGenerator,
)]
pub enum NameKind {
    /// A capability defined under `capabilities`.
    Capability,
    /// A capability under `capabilities` that has `steps`.
    Setup,
    /// A pool defined under `pools`.
    Pool,
    /// A hook defined under `plan-hooks`.
    Hook,
}

impl fmt::Display for NameKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Capability => "capability",
            Self::Setup => "setup capability",
            Self::Pool => "pool",
            Self::Hook => "plan hook",
        })
    }
}

impl NameKind {
    /// Builds the help text for a name of this kind that points at nothing.
    pub(crate) fn describe_fix(
        self,
        name: &str,
        near: Option<&str>,
        known: &[String],
    ) -> String {
        let guess = MisspeltName::lead_in(near);
        let known = known.join(", ");
        match self {
            Self::Capability => format!(
                "{guess}Known capabilities: {known}; \
                 to add `{name}`, define it under `capabilities`"
            ),
            Self::Setup => format!(
                "{guess}Setup capabilities: {known}; \
                 to add `{name}`, give a capability `steps` under \
                 `capabilities`"
            ),
            Self::Pool => format!("{guess}Pools: {known}"),
            Self::Hook => format!(
                "{guess}Plan hooks: {known}; \
                 to add `{name}`, define it under `plan-hooks`"
            ),
        }
    }
}

/// # Unknown Name Error
///
/// A diagnostic for a name in the config that points at nothing, with the place
/// where the name is written.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Diagnostic)]
#[error("unknown {kind} `{name}` {used_in}")]
pub struct UnknownNameError {
    /// The kind of definition that the name should have referred to.
    pub kind: NameKind,
    /// The name as the file wrote it.
    pub name: String,
    /// A phrase that says where the config used the name, such as "in profile
    /// `ci`".
    pub used_in: String,
    /// The config file name and text.
    #[source_code]
    pub src: NamedSource<Arc<str>>,
    /// The place in the file where the name is written.
    #[label("not a {kind}")]
    pub at: SourceSpan,
    /// The closest known name, the list of known names and how to define the
    /// missing one.
    #[help]
    pub help: String,
}
