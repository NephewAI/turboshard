//! Which problem a defect should cause.

use super::Defect;
use crate::actions::setups::{ActionRefError, ContextName, Problem};

impl Defect {
    /// Whether a problem is the one this defect should cause.
    pub(in super::super::super) fn explains(self, problem: &Problem) -> bool {
        match (self, problem) {
            (Self::BadSyntax | Self::Unclosed, Problem::Expression(_))
            | (Self::Inputs, Problem::InputsOutsideAction)
            | (Self::DuplicateId, Problem::DuplicateId { .. })
            | (Self::MissingAction, Problem::Action(_))
            | (Self::DockerAction, Problem::Docker { .. })
            | (Self::BadRuntime, Problem::Runtime { .. })
            | (
                Self::UnpinnedRemote,
                Problem::Reference(ActionRefError::NotPinned { .. }),
            )
            | (
                Self::DockerImage,
                Problem::Reference(ActionRefError::Docker { .. }),
            )
            | (Self::UnknownAfter, Problem::UnknownAfter { .. })
            | (Self::Cycle, Problem::Cycle { .. })
            | (Self::UnknownRead, Problem::UnknownStep { .. }) => true,
            (Self::Secrets, Problem::Unavailable { context }) => {
                *context == ContextName::Secrets
            }
            (Self::Vars, Problem::Unavailable { context }) => {
                *context == ContextName::Vars
            }
            (Self::Needs, Problem::Unavailable { context }) => {
                *context == ContextName::Needs
            }
            _ => false,
        }
    }
}
