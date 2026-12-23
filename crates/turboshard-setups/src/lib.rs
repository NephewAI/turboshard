//! This crate runs the setups of a shard. It holds the static checks of the
//! setups, the runner of their actions and steps, and the expressions that they
//! evaluate.

mod check;
mod contexts;
mod decoding;
mod error;
mod expr;
mod fetch;
pub mod protocol;
mod runner;
mod running;

#[cfg(test)]
mod lib_tests;

pub use check::recipe::SetupRecipe;
pub use check::{CheckError, CheckErrors, SetupPlan};
pub use contexts::{
    BaseEnv, ExpressionHelper, JobContexts, LogSink, RunContext, RunNumber,
    RunnerContext, RunnerDebug, SetupContexts, StopGraces,
};
pub use error::{FailedSetupError, InvalidSetupError, SetupError};
pub use expr::{ConditionStatus, ContextName};
pub use fetch::{
    DownloadError, NameError, RepoName, RepoOwner, RepoSlug, RepoZipball,
    SlugError, ZipballSource,
};
pub use runner::node::{PostOutcome, PostResult};
pub use running::RunningSetups;
pub use running::exports::SetupExports;
pub use running::output::StepOutput;
pub use running::timing::{SetupTiming, SetupVerdict};
