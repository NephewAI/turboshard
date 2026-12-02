//! The numbers of a shard profile, each checked to be above zero.

use std::num::{NonZeroU8, NonZeroU16};

use bolero_generator::{TypeGenerator, ValueGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A profile number that must be above zero.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("must be above zero, got 0")]
pub struct NotPositiveError;

/// Vcpus of one runner of the pool, from 1 to 64 when generated.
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
#[serde(try_from = "u16")]
#[serde(into = "u16")]
#[schemars(extend("minimum" = 1))]
pub struct CpuCount(
    #[generator(
        produce::<u16>()
            .with()
            .bounds(0..64)
            .map_gen(|n| NonZeroU16::MIN.saturating_add(n))
    )]
    NonZeroU16,
);

/// Gigabytes of memory per vcpu, from 1 to 16 when generated.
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
#[serde(try_from = "u16")]
#[serde(into = "u16")]
#[schemars(extend("minimum" = 1))]
pub struct RamPerCpu(
    #[generator(
        produce::<u16>()
            .with()
            .bounds(0..16)
            .map_gen(|n| NonZeroU16::MIN.saturating_add(n))
    )]
    NonZeroU16,
);

/// Tasks one runner runs at once: turbo's `--concurrency`.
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
#[serde(try_from = "u8")]
#[serde(into = "u8")]
#[schemars(extend("minimum" = 1))]
pub struct TaskConcurrency(
    #[generator(
        produce::<u8>()
            .with()
            .bounds(0..8)
            .map_gen(|n| NonZeroU8::MIN.saturating_add(n))
    )]
    NonZeroU8,
);

/// Implements what a number above zero needs: its checks, default and value.
macro_rules! positive {
    ($ty:ident, $int:ty, $nonzero:ty, $default:expr) => {
        impl $ty {
            /// The number.
            #[must_use]
            pub const fn as_number(self) -> $nonzero {
                self.0
            }
        }

        impl $ty {
            /// One.
            pub const ONE: Self = Self(<$nonzero>::MIN);
        }

        impl Default for $ty {
            fn default() -> Self {
                Self(<$nonzero>::MIN.saturating_add($default))
            }
        }

        impl TryFrom<$int> for $ty {
            type Error = NotPositiveError;

            fn try_from(value: $int) -> Result<Self, Self::Error> {
                <$nonzero>::new(value).map(Self).ok_or(NotPositiveError)
            }
        }

        impl From<$ty> for $int {
            fn from(value: $ty) -> Self {
                value.0.get()
            }
        }
    };
}

positive!(CpuCount, u16, NonZeroU16, 1);
positive!(RamPerCpu, u16, NonZeroU16, 3);
positive!(TaskConcurrency, u8, NonZeroU8, 1);
