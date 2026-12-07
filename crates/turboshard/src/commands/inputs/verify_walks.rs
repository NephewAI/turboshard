//! The `verify` input, which turns on a cross-check of the planner's walk
//! against turbo's.

use bolero_generator::TypeGenerator;
use serde::Deserialize;

/// # Walk Verification Mode
///
/// Whether `plan` also hashes the graph with the stock turbo walk to check its
/// own walk.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, TypeGenerator,
)]
#[serde(from = "bool")]
pub enum VerifyWalks {
    /// Hashes with the planner's walk alone.
    #[default]
    Skip,
    /// Also hashes with the stock walk and fails on any difference.
    Check,
}

impl From<bool> for VerifyWalks {
    fn from(on: bool) -> Self {
        if on { Self::Check } else { Self::Skip }
    }
}
