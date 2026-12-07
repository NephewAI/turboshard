//! The config file: its shape, where things are in it, and its names resolved.

mod capability;
mod error;
mod generated_text;
mod model;
mod resolve;

pub use capability::action::ActionRef;
pub use capability::definition::CapabilityDefinition;
pub use capability::step::{SetupStep, StepAction};
pub use error::misspelt::MisspeltName;
pub use error::{ActionRefError, ConfigError};
pub use model::RawConfig;
pub use model::capacity::{CapacityProbe, RunnerCapacity};
pub use resolve::loaded::LoadedConfig;
pub use resolve::profile::{FleetProbe, SelectedProfile};
pub use resolve::source::{ConfigSource, KeyPath};
pub use turboshard_plan::{StepId, StepInput};

#[cfg(test)]
mod tests;
