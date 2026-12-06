//! A tag the planner refused, with where it is written.

use std::fmt;

use thiserror::Error;
use turboshard_plan::PlanError;

use turboshard_setups::protocol::SourcePlace;

/// A tag that names nothing the config has, and where its turbo.json has it.
#[derive(Debug, Error)]
pub struct RefusedTagError {
    /// What the planner said.
    pub error: PlanError,
    /// The tag's literal in turbo.json, when it was found.
    pub at: Option<SourcePlace>,
    /// The closest known name.
    pub near: Option<String>,
}

impl fmt::Display for RefusedTagError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.error)?;
        if let Some(near) = &self.near {
            write!(f, " (did you mean `{near}`?)")?;
        }
        if let Some(place) = &self.at {
            write!(f, ", at {place}")?;
        }
        Ok(())
    }
}
