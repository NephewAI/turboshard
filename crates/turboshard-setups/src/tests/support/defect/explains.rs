//! Which problem a defect should cause.

use super::Defect;
use crate::{ContextName, SetupProblem};
use turboshard_config::ActionRefError;

impl Defect {
    /// Whether a problem is the one this defect should cause.
    pub(in super::super::super) fn explains(
        self,
        problem: &SetupProblem,
    ) -> bool {
        match (self, problem) {
            (Self::BadSyntax | Self::Unclosed, SetupProblem::Expression(_))
            | (Self::Inputs, SetupProblem::InputsOutsideAction)
            | (Self::DuplicateId, SetupProblem::DuplicateId { .. })
            | (Self::MissingAction, SetupProblem::Action(_))
            | (Self::DockerAction, SetupProblem::Docker { .. })
            | (
                Self::BadRuntime | Self::OldNode,
                SetupProblem::Runtime { .. },
            )
            | (
                Self::UnpinnedRemote,
                SetupProblem::Reference(ActionRefError::NotASha { .. }),
            )
            | (
                Self::DockerImage,
                SetupProblem::Reference(ActionRefError::Docker { .. }),
            )
            | (Self::UnknownAfter, SetupProblem::UnknownAfter { .. })
            | (Self::Cycle, SetupProblem::Cycle { .. })
            | (Self::UnknownRead, SetupProblem::UnknownStep { .. })
            | (Self::DuplicateCapability, SetupProblem::DuplicateCapability)
            | (
                Self::Foreign | Self::EnvExpression,
                SetupProblem::Unsupported { .. },
            ) => true,
            (_, SetupProblem::Unavailable { context }) => self.reads(*context),
            _ => false,
        }
    }

    /// Whether this defect reads the context, which setups can't.
    fn reads(self, context: ContextName) -> bool {
        match self {
            Self::Secrets => context == ContextName::Secrets,
            Self::Vars => context == ContextName::Vars,
            Self::Needs => context == ContextName::Needs,
            Self::Several => {
                matches!(context, ContextName::Secrets | ContextName::Vars)
            }
            _ => false,
        }
    }

    /// What every message for this defect holds, when it names something.
    pub(in super::super::super) fn says(self) -> Option<&'static str> {
        match self {
            Self::Cycle => Some("bad -> good -> bad"),
            Self::OldNode => Some("`node16`"),
            Self::Foreign => Some("only `run` and `uses` steps"),
            Self::EnvExpression => Some("can't be one expression"),
            _ => None,
        }
    }

    /// What every suggestion for this defect says; none when it has none.
    pub(in super::super::super) fn advice(self) -> Option<&'static str> {
        match self {
            Self::Secrets | Self::Vars | Self::Needs | Self::Several => {
                Some("env")
            }
            Self::UnpinnedRemote => Some("40-digit commit SHA"),
            Self::DockerAction => Some("composite or node action"),
            Self::Cycle => Some("remove an `after`"),
            _ => None,
        }
    }
}
