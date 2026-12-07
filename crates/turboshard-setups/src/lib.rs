//! A shard's setups: static checks, the action runner and its expressions.

mod check;
mod contexts;
mod error;
mod expr;
mod fetch;
pub mod protocol;
mod runner;
mod running;

#[cfg(test)]
mod tests;

pub use check::recipe::SetupRecipe;
pub use check::{CheckError, CheckErrors, SetupPlan};
pub use contexts::{
    BaseEnv, ExpressionHelper, LogSink, RunContext, RunNumber, RunnerArch,
    RunnerContext, RunnerDebug, RunnerOs, RunnerValueError, SetupContexts,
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
pub use running::timing::SetupTiming;
