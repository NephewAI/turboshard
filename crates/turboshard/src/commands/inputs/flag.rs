//! The flag and sampling inputs.

use std::num::NonZeroUsize;

use bolero_generator::TypeGenerator;
use serde::Deserialize;
use turboshard_plan::{CacheForce, TaskSample};

/// A flag input: `true` or `false`.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, TypeGenerator,
)]
#[serde(from = "bool")]
pub enum FlagInput {
    /// `false`.
    #[default]
    Off,
    /// `true`.
    On,
}

/// Keep every nth planned task; 0 keeps all.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, TypeGenerator,
)]
pub struct SampleEvery(#[generator(0..1000u32)] pub u32);

impl From<bool> for FlagInput {
    fn from(on: bool) -> Self {
        if on { Self::On } else { Self::Off }
    }
}

impl From<FlagInput> for CacheForce {
    fn from(switch: FlagInput) -> Self {
        match switch {
            FlagInput::Off => Self::Off,
            FlagInput::On => Self::On,
        }
    }
}

impl From<SampleEvery> for TaskSample {
    fn from(every: SampleEvery) -> Self {
        NonZeroUsize::new(usize::try_from(every.0).unwrap_or(1))
            .map_or(Self::All, Self::from)
    }
}
