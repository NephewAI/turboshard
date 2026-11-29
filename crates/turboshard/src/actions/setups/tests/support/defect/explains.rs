//! Which problem a defect should cause.

use super::Defect;
use crate::actions::setups::{ContextName, Problem};
use crate::config::ActionRefError;

impl Defect {
    /// Whether a problem is the one this defect should cause.
    pub(in super::super::super) fn explains(self, problem: &Problem) -> bool {
        match (self, problem) {
            (Self::BadSyntax | Self::Unclosed, Problem::Expression(_))
            | (Self::Inputs, Problem::InputsOutsideAction)
            | (Self::DuplicateId, Problem::DuplicateId { .. })
            | (Self::MissingAction, Problem::Action(_))
            | (Self::DockerAction, Problem::Docker { .. })
            | (Self::BadRuntime | Self::OldNode, Problem::Runtime { .. })
            | (
                Self::UnpinnedRemote,
                Problem::Reference(ActionRefError::NotASha { .. }),
            )
            | (
                Self::DockerImage,
                Problem::Reference(ActionRefError::Docker { .. }),
            )
            | (Self::UnknownAfter, Problem::UnknownAfter { .. })
            | (Self::Cycle, Problem::Cycle { .. })
            | (Self::UnknownRead, Problem::UnknownStep { .. })
            | (Self::DuplicateCapability, Problem::DuplicateCapability)
            | (
                Self::Foreign | Self::EnvExpression,
                Problem::Unsupported { .. },
            ) => true,
            (_, Problem::Unavailable { context }) => self.reads(*context),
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
