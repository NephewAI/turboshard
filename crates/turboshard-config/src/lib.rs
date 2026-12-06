//! The config file: its shape, where things are in it, and its names resolved.

mod generated_text;

mod action_ref;
mod capability_definition;
mod config_source;
mod error;
mod loaded_config;
mod misspelt_name;
mod model;
mod resolved_config;
mod runner_capacity;
mod selected_profile;
mod setup_step;

pub use action_ref::{ActionRef, ActionRefError};
pub use capability_definition::{
    ActionWithInputs, CapabilityDefinition, CapabilityError, CapabilitySetup,
};
pub use config_source::{ConfigSource, KeyPath};
pub use error::{ConfigError, NameKind, UnknownNameError};
pub(crate) use generated_text::{
    generate_commit_sha, generate_optional_text, generate_text,
};
pub use loaded_config::LoadedConfig;
pub use misspelt_name::MisspeltName;
pub use model::{
    FillableCollection, NonEmpty, OverlayExcept, PoolConfig, PoolNames,
    RawConfig, RunSettings, SchemaVersion, SelectConfig, TaskOverlay,
    TurboSettings,
};
pub use resolved_config::ResolvedConfig;
pub use runner_capacity::{CapacityError, CapacityProbe, RunnerCapacity};
pub use selected_profile::{FleetProbe, SelectedProfile};
pub use setup_step::{
    ScalarText, SetupStep, StepAction, StepError, StepId, StepInput,
};

#[cfg(test)]
mod tests;
