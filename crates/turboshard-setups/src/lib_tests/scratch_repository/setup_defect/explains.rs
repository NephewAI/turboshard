//! This module holds which problem a defect should cause.

use super::SetupDefect;
use crate::InvalidSetupError as Problem;
use crate::{ContextName, InvalidSetupError};
use turboshard_config::ActionRefError::{Docker, NotASha};

impl SetupDefect {
    /// Returns whether a problem is the one that this defect should cause.
    pub(super) fn explains_problem(self, problem: &InvalidSetupError) -> bool {
        match (self, problem) {
            (
                Self::BadSyntax | Self::Unclosed,
                Problem::ExprParse { .. } | Problem::ExprUnclosed { .. },
            )
            | (Self::ActionInputs, Problem::InputsOutsideAction)
            | (Self::DuplicateId, Problem::DuplicateId { .. })
            | (
                Self::MissingAction,
                Problem::ActionMissing { .. }
                | Problem::ActionUnreadable { .. }
                | Problem::ActionInvalid { .. },
            )
            | (Self::DockerAction, Problem::Docker { .. })
            | (Self::BadRuntime | Self::OldNode, Problem::Runtime { .. })
            | (Self::UnpinnedRemote, Problem::Reference(NotASha { .. }))
            | (Self::DockerImage, Problem::Reference(Docker { .. }))
            | (Self::UnknownAfter, Problem::UnknownAfter { .. })
            | (Self::SetupCycle, Problem::SetupCycle { .. })
            | (Self::UnknownRead, Problem::UnknownStep { .. })
            | (Self::DuplicateCapability, Problem::DuplicateCapability)
            | (
                Self::Foreign | Self::EnvExpression,
                Problem::Unsupported { .. },
            ) => true,
            (_, Problem::Unavailable { context }) => {
                self.reads_context(*context)
            }
            _ => false,
        }
    }

    /// Returns whether this defect reads the context, which setups cannot do.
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

    /// Returns what every message for this defect holds, when it names
    /// something.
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
}

impl SetupDefect {
    /// Returns how every message for this defect names its step, or `None` when
    /// it names none.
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
