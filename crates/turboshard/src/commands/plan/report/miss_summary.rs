//! The step summary of a plan that passes its miss limit.

use askama::Template;
use turboshard_plan::MissLimitError;

/// The template of the step summary: the count, the hint and the missed tasks.
#[derive(Template)]
#[template(path = "miss_summary.md.askama", escape = "none")]
pub(in crate::commands::plan) struct MissSummary<'a>(
    /// The tasks and the limit that they pass.
    pub(in crate::commands::plan) &'a MissLimitError,
);
