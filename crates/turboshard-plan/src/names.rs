//! Name newtypes shared by the config and the plan.

use std::fmt;

use bolero_generator::{TypeGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Defines a string newtype with a small alphabet for its generator.
macro_rules! name {
    ($(#[$doc:meta])* $ty:ident, $chars:expr, $len:expr) => {
        $(#[$doc])*
        #[derive(
            Debug,
            Clone,
            Default,
            PartialEq,
            Eq,
            PartialOrd,
            Ord,
            Hash,
            Serialize,
            Deserialize,
            JsonSchema,
            TypeGenerator,
        )]
        #[serde(transparent)]
        pub struct $ty(
            #[generator(
                produce::<String>()
                    .with()
                    .chars($chars)
                    .len($len)
            )]
            pub String,
        );

        impl fmt::Display for $ty {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }

        impl From<&str> for $ty {
            fn from(raw: &str) -> Self {
                Self(raw.to_owned())
            }
        }

        impl From<String> for $ty {
            fn from(raw: String) -> Self {
                Self(raw)
            }
        }
    };
}

name!(
    /// A capability's name: `browser`, `macos`.
    CapName, 'a'..='b', 1usize..=1
);
name!(
    /// A pool's key in the config.
    PoolName, 'a'..='b', 1usize..=1
);
name!(
    /// A job group: the key of one matrix in the matrices output.
    JobGroup, 'a'..='b', 1usize..=1
);
name!(
    /// A profile's key in the config.
    ProfileName, 'a'..='b', 1usize..=1
);
name!(
    /// An overlay's key in the config, from a task's `env:` tag.
    OverlayName, 'a'..='b', 1usize..=1
);
name!(
    /// An environment variable's name.
    EnvVar, 'A'..='B', 1usize..=1
);
name!(
    /// A task hash, as turbo prints it.
    TaskHash, 'a'..='d', 1usize..=2
);
name!(
    /// A workspace package's name, `//` for the root.
    PackageName, 'a'..='c', 1usize..=1
);
name!(
    /// A task's name inside its package: `test:web`.
    TaskName, 'a'..='c', 1usize..=1
);
name!(
    /// A key of the plan's `vars` input.
    TemplateVariable, 'a'..='c', 1usize..=1
);
name!(
    /// A runner label.
    Label, 'a'..='c', 1usize..=1
);
name!(
    /// A tag with no `needs:`, `pool:` or `env:` prefix.
    TagText, 'a'..='c', 1usize..=1
);
name!(
    /// A commit sha.
    Sha, 'a'..='f', 0usize..=4
);
name!(
    /// The event that triggered the run.
    Event, 'a'..='f', 0usize..=4
);
name!(
    /// Input text an error quotes, such as a template that failed to parse.
    InputText, 'a'..='z', 0usize..=6
);
name!(
    /// The text of a reason in an explanation or a note.
    ReasonText, 'a'..='z', 0usize..=6
);

name!(
    /// A value of the plan's `vars` input.
    VarValue, 'a'..='c', 0usize..=2
);
name!(
    /// What a template renders to.
    Rendered, 'a'..='c', 0usize..=2
);

name!(
    /// Why turbo has no hash for a task yet.
    HashReason, 'a'..='c', 0usize..=2
);

name!(
    /// A shard's name: `linux 3/33 · trx`.
    ShardName, 'a'..='c', 1usize..=1
);

name!(
    /// A setup step id, which later steps read outputs by.
    StepId, 'a'..='c', 1usize..=1
);
name!(
    /// The name of one of an action input.
    StepInput, 'a'..='c', 1usize..=1
);

/// The capabilities every config has, as host capabilities.
pub(crate) const BUILTIN_HOSTS: [&str; 5] =
    ["linux", "macos", "windows", "x64", "arm64"];
