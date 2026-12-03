//! Which problem a defect should cause.

use super::SetupDefect;
use crate::{ContextName, InvalidSetupError};
use turboshard_config::ActionRefError;

impl SetupDefect {
    /// Whether a problem is the one this defect should cause.
    pub(super) fn explains_problem(self, problem: &InvalidSetupError) -> bool {
        use ActionRefError::{Docker, NotASha};
        match (self, problem) {
            (
                Self::BadSyntax | Self::Unclosed,
                InvalidSetupError::Expression(_),
            )
            | (Self::ActionInputs, InvalidSetupError::InputsOutsideAction)
            | (Self::DuplicateId, InvalidSetupError::DuplicateId { .. })
            | (Self::MissingAction, InvalidSetupError::Action(_))
            | (Self::DockerAction, InvalidSetupError::Docker { .. })
            | (
                Self::BadRuntime | Self::OldNode,
                InvalidSetupError::Runtime { .. },
            )
            | (
                Self::UnpinnedRemote,
                InvalidSetupError::Reference(NotASha { .. }),
            )
            | (
                Self::DockerImage,
                InvalidSetupError::Reference(Docker { .. }),
            )
            | (Self::UnknownAfter, InvalidSetupError::UnknownAfter { .. })
            | (Self::SetupCycle, InvalidSetupError::SetupCycle { .. })
            | (Self::UnknownRead, InvalidSetupError::UnknownStep { .. })
            | (
                Self::DuplicateCapability,
                InvalidSetupError::DuplicateCapability,
            )
            | (
                Self::Foreign | Self::EnvExpression,
                InvalidSetupError::Unsupported { .. },
            ) => true,
            (_, InvalidSetupError::Unavailable { context }) => {
                self.reads_context(*context)
            }
            _ => false,
        }
    }

    /// Whether this defect reads the context, which setups can't.
    fn reads_context(self, context: ContextName) -> bool {
        match self {
            Self::Secrets | Self::SecretCondition => {
                context == ContextName::Secrets
            }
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
            Self::SetupCycle => Some("wait on each other: bad -> good -> bad"),
            Self::Secrets | Self::SecretCondition => Some("`secrets`"),
            Self::Vars => Some("`vars`"),
            Self::Needs => Some("`needs`"),
            Self::OldNode => Some("`node16`"),
            Self::Foreign => Some("only `run` and `uses` steps"),
            Self::EnvExpression => Some("can't be one expression"),
            _ => None,
        }
    }

    /// What every suggestion for this defect says; none when it has none.
    pub(in super::super::super) fn suggests_text(self) -> Option<&'static str> {
        match self {
            Self::Secrets
            | Self::Vars
            | Self::Needs
            | Self::Several
            | Self::SecretCondition => Some("env"),
            Self::UnpinnedRemote => Some("40-digit commit SHA"),
            Self::DockerAction => Some("composite or node action"),
            Self::SetupCycle => Some("remove an `after`"),
            _ => None,
        }
    }
}

impl SetupDefect {
    /// How every message for this defect names its step; none when it has none.
    pub(in super::super::super) fn names_step(self) -> Option<&'static str> {
        match self {
            Self::UnknownAfter
            | Self::SetupCycle
            | Self::UnknownRead
            | Self::DuplicateCapability => None,
            Self::DuplicateId => Some(", step `good1`"),
            Self::DockerAction => Some(", step `$/.github/actions/dockerized`"),
            Self::BadRuntime => Some(", step `$/.github/actions/python`"),
            Self::OldNode => Some(", step `$/.github/actions/old`"),
            Self::Several => Some(", step `#"),
            _ => Some(", step `#1`"),
        }
    }
}
