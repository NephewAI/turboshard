//! Which problem a defect should cause.

use super::SetupDefect;
use crate::{ContextName, SetupProblem};
use turboshard_config::ActionRefError;

impl SetupDefect {
    /// Whether a problem is the one this defect should cause.
    pub(super) fn explains_problem(self, problem: &SetupProblem) -> bool {
        use ActionRefError::{Docker, NotASha};
        match (self, problem) {
            (Self::BadSyntax | Self::Unclosed, SetupProblem::Expression(_))
            | (Self::ActionInputs, SetupProblem::InputsOutsideAction)
            | (Self::DuplicateId, SetupProblem::DuplicateId { .. })
            | (Self::MissingAction, SetupProblem::Action(_))
            | (Self::DockerAction, SetupProblem::Docker { .. })
            | (
                Self::BadRuntime | Self::OldNode,
                SetupProblem::Runtime { .. },
            )
            | (Self::UnpinnedRemote, SetupProblem::Reference(NotASha { .. }))
            | (Self::DockerImage, SetupProblem::Reference(Docker { .. }))
            | (Self::UnknownAfter, SetupProblem::UnknownAfter { .. })
            | (Self::SetupCycle, SetupProblem::SetupCycle { .. })
            | (Self::UnknownRead, SetupProblem::UnknownStep { .. })
            | (Self::DuplicateCapability, SetupProblem::DuplicateCapability)
            | (
                Self::Foreign | Self::EnvExpression,
                SetupProblem::Unsupported { .. },
            ) => true,
            (_, SetupProblem::Unavailable { context }) => {
                self.reads_context(*context)
            }
            _ => false,
        }
    }

    /// Whether this defect reads the context, which setups can't.
    fn reads_context(self, context: ContextName) -> bool {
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
    pub(in super::super::super) fn names_in_messages(
        self,
    ) -> Option<&'static str> {
        match self {
            Self::SetupCycle => Some("bad -> good -> bad"),
            Self::OldNode => Some("`node16`"),
            Self::Foreign => Some("only `run` and `uses` steps"),
            Self::EnvExpression => Some("can't be one expression"),
            _ => None,
        }
    }

    /// What every suggestion for this defect says; none when it has none.
    pub(in super::super::super) fn suggests_text(self) -> Option<&'static str> {
        match self {
            Self::Secrets | Self::Vars | Self::Needs | Self::Several => {
                Some("env")
            }
            Self::UnpinnedRemote => Some("40-digit commit SHA"),
            Self::DockerAction => Some("composite or node action"),
            Self::SetupCycle => Some("remove an `after`"),
            _ => None,
        }
    }
}
