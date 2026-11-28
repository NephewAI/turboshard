//! A tag the planner refused, with where it is written.

use std::fmt;

use turboshard_plan::PlanError;

use crate::actions::protocol::Message;
use crate::exit::{Classified, Exit, Location};

/// A tag that names nothing the config has, and where its turbo.json has it.
#[derive(Debug)]
pub struct TagProblem {
    /// What the planner said.
    pub error: PlanError,
    /// The tag's literal in turbo.json, when it was found.
    pub at: Option<Location>,
    /// The closest known name.
    pub near: Option<Message>,
}

impl fmt::Display for TagProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.error)?;
        if let Some(near) = &self.near {
            write!(f, " (did you mean `{near}`?)")?;
        }
        if let Some(Location { file, line, column }) = &self.at {
            write!(f, ", at {file}:{line}:{column}")?;
        }
        Ok(())
    }
}

impl std::error::Error for TagProblem {}

impl Classified for TagProblem {
    fn exit(&self) -> Exit {
        self.error.exit()
    }

    fn location(&self) -> Option<Location> {
        self.at.clone()
    }
}
