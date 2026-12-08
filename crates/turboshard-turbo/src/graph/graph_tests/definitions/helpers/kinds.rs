//! The choices that a generated task definition varies: caching, command,
//! script, tag and pass-through variable.

use bolero_generator::TypeGenerator;

/// Whether the dependency task's outputs are cached.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(crate) enum CachingChoice {
    /// The task is cached.
    On,
    /// The task sets `"cache": false`.
    Off,
}

/// The `command` override of the dependency task in `turbo.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(crate) enum CommandChoice {
    /// There is no override, so the package's own script decides.
    Native,
    /// The override is an argument vector.
    Argv,
    /// The override is `null`, which opts the task out of running a command.
    OptOut,
}

/// Whether the package defines the dependency task's script.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(crate) enum DefinedChoice {
    /// The package defines the script.
    Yes,
    /// The package does not define the script.
    No,
}

impl CommandChoice {
    /// Returns the `turbo.json` fields that the override adds.
    pub(crate) const fn json_text(self) -> &'static str {
        match self {
            Self::Native => "",
            Self::Argv => r#","command":["echo","gen"]"#,
            Self::OptOut => r#","command":null"#,
        }
    }

    /// Reports whether the task runs a script, given what the package defines.
    pub(crate) fn is_scripted_with(self, defined: DefinedChoice) -> bool {
        match self {
            Self::Argv => true,
            Self::OptOut => false,
            Self::Native => defined == DefinedChoice::Yes,
        }
    }
}

/// Whether the dependency task lists a tag of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(crate) enum TagChoice {
    /// The task lists no tags.
    Absent,
    /// The task lists one plain tag.
    Present,
}

/// Whether the dependency task passes an environment variable through.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(crate) enum PassChoice {
    /// The task passes no variables through.
    Absent,
    /// The task passes one variable through.
    Present,
}

impl TagChoice {
    /// Returns the `turbo.json` fields that the tag adds.
    pub(crate) const fn json_text(self) -> &'static str {
        match self {
            Self::Absent => "",
            Self::Present => r#","tags":["plain"]"#,
        }
    }
}

impl PassChoice {
    /// Returns the `turbo.json` fields that the variable adds.
    pub(crate) const fn json_text(self) -> &'static str {
        match self {
            Self::Absent => "",
            Self::Present => r#","passThroughEnv":["PASSED_VAR"]"#,
        }
    }
}
