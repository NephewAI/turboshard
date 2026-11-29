//! The config file: its shape, where things are in it, and its names resolved.

mod text;

mod action_ref;
mod capability;
mod capacity;
mod error;
mod load;
mod model;
mod nearest;
mod one_of;
mod place;
mod resolve;
mod selected;
mod source;
mod span;
mod step;

pub use action_ref::{ActionRef, ActionRefError, CommitSha};
pub use capability::{
    CapabilityError, CapabilitySetup, ResolvedCapability, SetupMap,
};
pub use capacity::{CapacityError, CapacityProbe, RunnerCapacity};
pub use error::{ConfigError, ConfigProblems, NameKind, UnknownName};
pub use load::LoadedConfig;
pub use model::{
    FillableCollection, NonEmpty, OverlayExcept, PoolConfig, PoolNames,
    RawConfig, RunSettings, SchemaVersion, SelectConfig, TaskOverlay,
    TurboSettings,
};
pub use nearest::{BorrowedName, NearestName};
pub use place::{SourceColumn, SourceLine, SourcePlace};
pub use resolve::{ResolvedConfig, SourceLocator};
pub use selected::{FleetProbe, SelectedProfile};
pub use source::{SourceOffset, SourceText};
pub use span::{ItemIndex, KeyPath, KeySpan, SpanIndex};
pub use step::{ScalarText, SetupStep, StepAction, StepError};
pub use text::{StepId, StepInput};
pub(crate) use text::{generate_optional_text, generate_text};

#[cfg(test)]
mod tests;
