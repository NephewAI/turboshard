//! When a part of a shard's traces is full.

use turboshard_turbo::TraceBytes;

/// How many traces fill a part, so that a shard that is stopped keeps the
/// parts filled before.
const PART_TRACES: usize = 50;

/// How much trace text fills a part.
const PART_BYTES: u64 = 16_000_000;

/// # Part Limits
///
/// What fills a part of a shard's traces; a part is stored as soon as it
/// reaches either limit.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PartLimits {
    /// The number of traces.
    pub(crate) traces: usize,
    /// The size of the traces' JSON text.
    pub(crate) bytes: TraceBytes,
}

impl Default for PartLimits {
    fn default() -> Self {
        Self {
            traces: PART_TRACES,
            bytes: TraceBytes(PART_BYTES),
        }
    }
}
