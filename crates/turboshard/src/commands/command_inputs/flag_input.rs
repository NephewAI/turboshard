//! The flag input.

use bolero_generator::TypeGenerator;
use serde::Deserialize;
use turboshard_plan::CacheForce;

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
