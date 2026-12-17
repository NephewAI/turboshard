//! String newtypes for the names, labels and text that the config and the plan
//! share.

use std::fmt;

use bolero_generator::{TypeGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Defines a string newtype that serializes transparently and generates short
/// test values.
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
    /// # Capability Name
    ///
    /// The name of a runner capability, such as `browser` or `macos`.
    CapName, 'a'..='b', 1usize..=1
);
name!(
    /// # Pool Name
    ///
    /// The key of a runner pool in the config.
    PoolName, 'a'..='b', 1usize..=1
);
name!(
    /// # Job Group Name
    ///
    /// The key of one matrix in the matrices output, which names a group of
    /// shards.
    JobGroup, 'a'..='b', 1usize..=1
);
name!(
    /// # Profile Name
    ///
    /// The key of a runner profile in the config.
    ProfileName, 'a'..='b', 1usize..=1
);
name!(
    /// # Overlay Name
    ///
    /// The key of an environment overlay in the config, which a task selects
    /// with an `env:` tag.
    OverlayName, 'a'..='b', 1usize..=1
);
name!(
    /// # Environment Variable Name
    ///
    /// The name of an environment variable, such as `CI` or `NODE_OPTIONS`.
    EnvVar, 'A'..='B', 1usize..=1
);
name!(
    /// # Task Hash
    ///
    /// The hash of a task as turbo prints it in a dry run.
    TaskHash, 'a'..='d', 1usize..=2
);
name!(
    /// # Short Hash
    ///
    /// The first eight characters of a hash, which tell two hashes of one
    /// component apart while keeping the plan small. An empty one stands for an
    /// environment variable whose value is empty.
    ShortHash, 'a'..='d', 0usize..=2
);
name!(
    /// # Workspace Package Name
    ///
    /// The name of a workspace package, or `//` for the repository root.
    PackageName, 'a'..='c', 1usize..=1
);
name!(
    /// # Package Task Name
    ///
    /// The name of a task inside its package, such as `test:web`.
    TaskName, 'a'..='c', 1usize..=1
);
name!(
    /// # Template Variable Name
    ///
    /// A key of the `vars` input that templates can reference.
    TemplateVariable, 'a'..='c', 1usize..=1
);
name!(
    /// # Runner Label
    ///
    /// A GitHub runner label that a pool places in `runs-on`.
    Label, 'a'..='c', 1usize..=1
);
name!(
    /// # Plain Task Tag
    ///
    /// A task tag that has no `needs:`, `pool:`, `env:` or `before:` prefix.
    TagText, 'a'..='c', 1usize..=1
);
name!(
    /// # Commit SHA
    ///
    /// The commit hash of the run, as GitHub reports it.
    Sha, 'a'..='f', 0usize..=4
);
name!(
    /// # Trigger Event Name
    ///
    /// The name of the GitHub event that triggered the run, such as `push` or
    /// `pull_request`.
    Event, 'a'..='f', 0usize..=4
);
name!(
    /// # Quoted Input Text
    ///
    /// Input text that an error quotes back to the user, such as a template
    /// that failed to parse.
    InputText, 'a'..='z', 0usize..=6
);
name!(
    /// # Reason Text
    ///
    /// The text of a reason that an explanation or a note gives.
    ReasonText, 'a'..='z', 0usize..=6
);

name!(
    /// # Template Variable Value
    ///
    /// A value in the `vars` input that templates substitute.
    VarValue, 'a'..='c', 0usize..=2
);
name!(
    /// # Rendered Template
    ///
    /// The text a template produces after variable substitution.
    Rendered, 'a'..='c', 0usize..=2
);

name!(
    /// # Missing Hash Reason
    ///
    /// The reason turbo gives for having no hash for a task yet.
    HashReason, 'a'..='c', 0usize..=2
);

name!(
    /// # Shard Name
    ///
    /// The display name of a shard, such as `linux 3/33 · trx`.
    ShardName, 'a'..='c', 1usize..=1
);

name!(
    /// # Setup Step Id
    ///
    /// The id of a setup step, which later steps use to read its outputs.
    StepId, 'a'..='c', 1usize..=1
);
name!(
    /// # Setup Step Input Name
    ///
    /// The name of one input of a setup step's action.
    StepInput, 'a'..='c', 1usize..=1
);

/// The host capabilities every config has: three operating systems and two
/// architectures.
pub(crate) const BUILTIN_HOSTS: [&str; 5] =
    ["linux", "macos", "windows", "x64", "arm64"];
