//! The config file: its shape, where things are in it, and its names resolved.

mod generated_text;

mod action_ref;
mod capability_definition;
mod error;
mod loaded_config;
mod misspelt_name;
mod model;
mod resolved_config;
mod runner_capacity;
mod selected_profile;
mod setup_step;
mod source_locator;
mod source_place;
mod source_text;
mod span;

pub use action_ref::{ActionRef, ActionRefError};
pub use capability_definition::{
    ActionWithInputs, CapabilityDefinition, CapabilityError, CapabilitySetup,
};
pub use error::{ConfigError, NameKind, UnknownNameError, UnknownNames};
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
pub use source_locator::SourceLocator;
pub use source_place::{SourceColumn, SourceLine, SourcePlace};
pub use source_text::{SourceOffset, SourceText};
pub use span::{ItemIndex, KeyPath, KeySpan, SpanIndex};

#[cfg(test)]
mod tests;
