//! The decision of when a pool of held members starts its batch.

use bolero_generator::{TypeGenerator, produce};
use turboshard_plan::MaxBatchMembers;

/// What a pool holds and what the run has to spare, which decide whether its
/// batch starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(super) struct PoolCounts {
    /// The members that wait in the pool.
    #[generator(produce::<u16>().with().bounds(0..300))]
    pub(super) waiting: u16,
    /// The most members in one batch.
    pub(super) max_members: MaxBatchMembers,
    /// The members of the pool's definition that may still join it.
    #[generator(produce::<u16>().with().bounds(0..3))]
    pub(super) coming: u16,
    /// The slots that no ready task can use.
    #[generator(produce::<u8>().with().bounds(0..3))]
    pub(super) idle_slots: u8,
}

/// Why a pool starts its batch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PoolRelease {
    /// The pool holds as many members as a batch takes.
    Full,
    /// No other member can still become ready in this shard.
    Exhausted,
    /// A slot would idle otherwise.
    Idle,
}

impl PoolRelease {
    /// Says in words why the pool starts its batch.
    pub(super) const fn describe_reason(self) -> &'static str {
        match self {
            Self::Full => "the pool reached max-members",
            Self::Exhausted => {
                "no other member can still become ready in this shard"
            }
            Self::Idle => "no other ready task could use the free slot",
        }
    }
}

impl PoolCounts {
    /// Gives the most members that one batch of the pool takes.
    pub(super) fn count_batch_room(self) -> usize {
        usize::from(u16::from(self.max_members))
    }

    /// Decides whether the pool starts a batch now and why; `None` means it
    /// keeps waiting.
    pub(super) fn decide_release(self) -> Option<PoolRelease> {
        let waiting = usize::from(self.waiting);
        match (waiting, self.coming, self.idle_slots) {
            (0, ..) => None,
            _ if waiting >= self.count_batch_room() => Some(PoolRelease::Full),
            (_, 0, _) => Some(PoolRelease::Exhausted),
            (_, _, 0) => None,
            _ => Some(PoolRelease::Idle),
        }
    }
}
