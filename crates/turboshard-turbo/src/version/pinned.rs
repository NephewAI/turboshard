//! The turbo version a repository pins.

use super::pin_source::PinSource;
use crate::version::TurboVersion;

/// The turbo version a repository pins, and where that came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PinnedVersion {
    /// The version.
    pub version: TurboVersion,
    /// Where it came from.
    pub source: PinSource,
}
