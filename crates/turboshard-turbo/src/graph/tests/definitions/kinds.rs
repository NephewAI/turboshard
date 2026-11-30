//! What a generated task definition varies.

use bolero_generator::TypeGenerator;

/// Whether the dependency task's outputs are cached.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(super) enum CachingChoice {
    /// Cached.
    On,
    /// `"cache": false`.
    Off,
}

/// The `command` override of the dependency task in turbo.json.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(super) enum CommandChoice {
    /// None: the package's own script decides.
    Native,
    /// An argument vector.
    Argv,
    /// `null`.
    OptOut,
}

/// Whether the package defines the dependency task's script.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(super) enum DefinedChoice {
    /// It does.
    Yes,
    /// It does not.
    No,
}

impl CommandChoice {
    /// The turbo.json fields the override adds.
    pub(super) const fn json_text(self) -> &'static str {
        match self {
            Self::Native => "",
            Self::Argv => r#","command":["echo","gen"]"#,
            Self::OptOut => r#","command":null"#,
        }
    }

    /// Whether the task runs a script, given what the package defines.
    pub(super) fn is_scripted_with(self, defined: DefinedChoice) -> bool {
        match self {
            Self::Argv => true,
            Self::OptOut => false,
            Self::Native => defined == DefinedChoice::Yes,
        }
    }
}

/// Whether the dependency task lists a tag of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(super) enum TagChoice {
    /// No tags.
    Absent,
    /// One plain tag.
    Present,
}

/// Whether the dependency task passes a variable through.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(super) enum PassChoice {
    /// No variables.
    Absent,
    /// One variable.
    Present,
}

impl TagChoice {
    /// The turbo.json fields the tag adds.
    pub(super) const fn json_text(self) -> &'static str {
        match self {
            Self::Absent => "",
            Self::Present => r#","tags":["plain"]"#,
        }
    }
}

impl PassChoice {
    /// The turbo.json fields the variable adds.
    pub(super) const fn json_text(self) -> &'static str {
        match self {
            Self::Absent => "",
            Self::Present => r#","passThroughEnv":["PASSED_VAR"]"#,
        }
    }
}
