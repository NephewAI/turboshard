//! One way a setup can be wrong, or none.

mod explains;
mod setups;
mod steps;
mod verify;

/// One way a setup can be wrong, or none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in super::super) enum Defect {
    /// Nothing is wrong.
    Valid,
    /// `${{ 1 + }}`.
    BadSyntax,
    /// `${{ github.sha`.
    Unclosed,
    /// Reads `secrets`.
    Secrets,
    /// Reads `vars`.
    Vars,
    /// Reads `needs`.
    Needs,
    /// Reads `inputs` outside an action.
    Inputs,
    /// A step id another setup has.
    DuplicateId,
    /// A local action with no `action.yml`.
    MissingAction,
    /// A Docker action.
    DockerAction,
    /// An action that runs python.
    BadRuntime,
    /// A remote action pinned to a tag.
    UnpinnedRemote,
    /// A `docker://` step.
    DockerImage,
    /// An `after` with no setup.
    UnknownAfter,
    /// Two setups after each other.
    Cycle,
    /// Reads the output of a step nobody has.
    UnknownRead,
}

impl Defect {
    /// Every defect.
    pub(in super::super) const ALL: [Self; 16] = [
        Self::Valid,
        Self::BadSyntax,
        Self::Unclosed,
        Self::Secrets,
        Self::Vars,
        Self::Needs,
        Self::Inputs,
        Self::DuplicateId,
        Self::MissingAction,
        Self::DockerAction,
        Self::BadRuntime,
        Self::UnpinnedRemote,
        Self::DockerImage,
        Self::UnknownAfter,
        Self::Cycle,
        Self::UnknownRead,
    ];
}
