//! Whether `plan` checks turbo's stock walk against its own.

use bolero_generator::TypeGenerator;
use serde::Deserialize;

/// Whether `plan` also hashes with turbo's stock walk.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, TypeGenerator,
)]
#[serde(from = "bool")]
pub enum VerifyWalks {
    /// Hash with the planner's walk alone.
    #[default]
    Skip,
    /// Also hash with the stock walk, and fail on any difference.
    Check,
}

impl From<bool> for VerifyWalks {
    fn from(on: bool) -> Self {
        if on { Self::Check } else { Self::Skip }
    }
}
