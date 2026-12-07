//! Number newtypes of a shard profile, each checked to be above zero.

use std::num::{NonZeroU8, NonZeroU16};

use bolero_generator::{TypeGenerator, ValueGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// # Runner Vcpu Count
///
/// The vcpus of one runner of the pool. It must be above zero, and generated
/// values run from 1 to 64.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(transparent)]
pub struct CpuCount(
    #[generator(
        produce::<u16>()
            .with()
            .bounds(0..64)
            .map_gen(|n| NonZeroU16::MIN.saturating_add(n))
    )]
    NonZeroU16,
);

/// # Memory Per Vcpu
///
/// The gigabytes of memory per vcpu. It must be above zero, and generated
/// values run from 1 to 16.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(transparent)]
pub struct RamPerCpu(
    #[generator(
        produce::<u16>()
            .with()
            .bounds(0..16)
            .map_gen(|n| NonZeroU16::MIN.saturating_add(n))
    )]
    NonZeroU16,
);

/// # Task Concurrency
///
/// The number of tasks that one runner runs at once, which is turbo's
/// `--concurrency`. It must be above zero.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(transparent)]
pub struct TaskConcurrency(
    #[generator(
        produce::<u8>()
            .with()
            .bounds(0..8)
            .map_gen(|n| NonZeroU8::MIN.saturating_add(n))
    )]
    NonZeroU8,
);

/// Implements the default, the conversions and the value access that a number
/// above zero needs.
macro_rules! positive {
    ($ty:ident, $int:ty, $nonzero:ty, $default:expr) => {
        impl Default for $ty {
            fn default() -> Self {
                Self(<$nonzero>::MIN.saturating_add($default))
            }
        }

        impl From<$ty> for $nonzero {
            fn from(value: $ty) -> Self {
                value.0
            }
        }

        impl From<$ty> for $int {
            fn from(value: $ty) -> Self {
                value.0.get()
            }
        }
    };
}

impl TaskConcurrency {
    /// A concurrency of one task at a time.
    pub const ONE: Self = Self(NonZeroU8::MIN);
}

positive!(CpuCount, u16, NonZeroU16, 1);
positive!(RamPerCpu, u16, NonZeroU16, 3);
positive!(TaskConcurrency, u8, NonZeroU8, 1);
