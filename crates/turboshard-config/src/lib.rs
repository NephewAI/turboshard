//! The turboshard config file: its deserialized shape, source locations for
//! error reports, and name resolution.

mod capability;
mod error;
mod generated_text;
mod github_yaml;
mod model;
mod resolve;

pub use capability::action::ActionRef;
pub use capability::definition::CapabilityDefinition;
pub use capability::hook_output::{HookOutput, HookOutputError};
pub use capability::plan_hook::{HookMoment, PlanHook};
pub use capability::step::{
    ControlAction, ControlStep, ParallelStep, ScalarText, SetupStep,
    StepAction, WaitAllMarker, WaitedIds, WorkStep,
};
pub use error::misspelt::MisspeltName;
pub use error::{ActionRefError, ConfigError};
pub use github_yaml::GithubYaml;
pub use model::RawConfig;
pub use model::capacity::{CapacityProbe, RunnerCapacity};
pub use resolve::loaded::LoadedConfig;
pub use resolve::profile::{
    FleetProbe, GroupChoice, GroupChoiceError, RunnerGroups, SelectedProfile,
};
pub use resolve::source::{ConfigSource, KeyPath};
pub use turboshard_plan::{StepId, StepInput};

#[cfg(test)]
mod lib_tests;
