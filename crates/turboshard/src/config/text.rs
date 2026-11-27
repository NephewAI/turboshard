//! The model's text newtypes, with small alphabets for generated configs.

/// Declares a text newtype that reads, writes and describes itself as a string.
macro_rules! config_text {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(
            Debug,
            Clone,
            Default,
            PartialEq,
            Eq,
            PartialOrd,
            Ord,
            serde::Serialize,
            serde::Deserialize,
            schemars::JsonSchema,
            bolero_generator::TypeGenerator,
        )]
        #[serde(transparent)]
        pub struct $name(
            #[generator(
                bolero_generator::produce::<String>()
                    .with()
                    .chars('a'..='c')
                    .len(1usize..=3)
            )]
            pub String,
        );

        impl From<&str> for $name {
            fn from(text: &str) -> Self {
                Self(text.to_owned())
            }
        }

        impl From<String> for $name {
            fn from(text: String) -> Self {
                Self(text)
            }
        }

        impl AsRef<str> for $name {
            fn as_ref(&self) -> &str {
                &self.0
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

pub(crate) use config_text;

config_text!(
    /// A task `turbo run` takes, such as `check` or `@nephew/app#check:phone`.
    TurboTarget
);
config_text!(
    /// A ref to diff against, such as `origin/main`.
    BaseRef
);
config_text!(
    /// The name of an org runner group.
    RunnerGroup
);
config_text!(
    /// A step's id.
    StepId
);
config_text!(
    /// A step's display name.
    StepName
);
config_text!(
    /// An expression or flag in a step's `if`.
    StepCondition
);
config_text!(
    /// A shell script a step runs.
    Script
);
config_text!(
    /// The shell a step runs its script in.
    ShellName
);
config_text!(
    /// The directory a step runs in.
    WorkingDirectory
);
config_text!(
    /// The name of one of an action's inputs.
    StepInput
);
config_text!(
    /// A path inside the repository, after the `$/`.
    RepoPath
);
config_text!(
    /// The owner of a remote action's repository.
    RemoteOwner
);
config_text!(
    /// A remote action's repository, without its owner.
    RemoteRepo
);
config_text!(
    /// A path inside a remote action's repository.
    ActionPath
);
