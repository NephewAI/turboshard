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
mod resolve;
mod selected;
mod source;
mod span;
mod step;

pub use action_ref::{ActionRef, ActionRefError, CommitSha};
pub use capability::{Capability, CapabilityError, Setup, Uses};
pub use capacity::{Capacity, CapacityError, Probe};
pub use error::{
    ConfigError, NameKind, Problems, UnknownName, Usage, WrittenName,
};
pub use load::Loaded;
pub use model::{
    Except, Many, NonEmpty, Overlay, Pool, PoolNames, RawConfig, RunSettings,
    Select, Turbo, Version,
};
pub use nearest::{Nearest, Word};
pub use resolve::{Config, Locator};
pub use selected::{FleetProbe, Selected};
pub use source::{Offset, SourceText};
pub use span::{ItemIndex, KeyPath, Segment, Span, SpanIndex};
pub use step::{ScalarText, Step, StepAction, StepError};
pub(crate) use text::config_text;
pub use text::{
    ActionPath, BaseRef, RemoteOwner, RemoteRepo, RepoPath, RunnerGroup,
    Script, ShellName, StepCondition, StepId, StepInput, StepName, TurboTarget,
    WorkingDirectory,
};

#[cfg(test)]
mod tests;
