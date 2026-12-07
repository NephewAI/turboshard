//! This module holds one way in which a setup can be wrong, or none.

mod explains;
mod setups;
mod steps;
mod verify;

/// One way in which a setup can be wrong, or none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in super::super) enum SetupDefect {
    /// Nothing is wrong.
    Valid,
    /// The expression `${{ 1 + }}`.
    BadSyntax,
    /// The unclosed expression `${{ github.sha`.
    Unclosed,
    /// The setup reads `secrets`.
    Secrets,
    /// The setup reads `vars`.
    Vars,
    /// The setup reads `needs`.
    Needs,
    /// The setup reads `inputs` outside an action.
    ActionInputs,
    /// A step id that another setup has.
    DuplicateId,
    /// A local action with no `action.yml`.
    MissingAction,
    /// A Docker action.
    DockerAction,
    /// An action that runs python.
    BadRuntime,
    /// An action that runs `node16`.
    OldNode,
    /// A remote action pinned to a tag.
    UnpinnedRemote,
    /// A `docker://` step.
    DockerImage,
    /// An `after` with no setup.
    UnknownAfter,
    /// Two setups that come after each other.
    SetupCycle,
    /// A read of the output of a step that nobody has.
    UnknownRead,
    /// Two setups for one capability.
    DuplicateCapability,
    /// A `wait` step, which only a workflow runs.
    Foreign,
    /// An `env` written as one expression.
    EnvExpression,
    /// A read of `secrets` in one step and of `vars` in another.
    Several,
    /// A read of `secrets` in an `if`.
    SecretCondition,
}

impl SetupDefect {
    /// Lists every defect.
    pub(in super::super) const ALL: [Self; 22] = [
        Self::Valid,
        Self::BadSyntax,
        Self::Unclosed,
        Self::Secrets,
        Self::Vars,
        Self::Needs,
        Self::ActionInputs,
        Self::DuplicateId,
        Self::MissingAction,
        Self::DockerAction,
        Self::BadRuntime,
        Self::OldNode,
        Self::UnpinnedRemote,
        Self::DockerImage,
        Self::UnknownAfter,
        Self::SetupCycle,
        Self::UnknownRead,
        Self::DuplicateCapability,
        Self::Foreign,
        Self::EnvExpression,
        Self::Several,
        Self::SecretCondition,
    ];
}
