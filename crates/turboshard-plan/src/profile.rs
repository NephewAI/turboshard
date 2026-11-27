//! A pool's shard profile: how big a runner is and how fast it works.

mod numbers;

use bolero_generator::TypeGenerator;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub use numbers::{BadSpeed, Concurrency, Cpus, NotPositive, RamPerCpu, Speed};

/// The size and speed of one runner of a pool.
///
/// # Examples
///
/// ```
/// use turboshard_plan::{Concurrency, Cpus, ShardProfile};
///
/// let profile: ShardProfile = serde_json::from_str(r#"{"cpus": 8}"#).unwrap();
/// assert_eq!(profile.cpus, Cpus(8));
/// assert_eq!(profile.concurrency, Concurrency(2));
/// assert!(serde_json::from_str::<ShardProfile>(r#"{"cpus": 0}"#).is_err());
/// ```
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(rename_all = "kebab-case", deny_unknown_fields, default)]
pub struct ShardProfile {
    /// Vcpus of a runner; 2 by default.
    pub cpus: Cpus,
    /// Gigabytes of memory per vcpu; 4 by default.
    pub ram_per_cpu: RamPerCpu,
    /// Tasks a runner runs at once; 2 by default.
    pub concurrency: Concurrency,
    /// Relative speed; 1.0 by default.
    pub speed: Speed,
}

impl Default for ShardProfile {
    fn default() -> Self {
        Self {
            cpus: Cpus(2),
            ram_per_cpu: RamPerCpu(4),
            concurrency: Concurrency(2),
            speed: Speed(1.0),
        }
    }
}

/// Gigabytes of memory of one runner: cpus times ram-per-cpu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Ram(pub u32);

/// Test-runner workers per task: cpus over concurrency, at least one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Workers(pub u16);

impl ShardProfile {
    /// Memory of one runner.
    #[must_use]
    pub fn ram(&self) -> Ram {
        Ram(u32::from(self.cpus.0)
            .saturating_mul(u32::from(self.ram_per_cpu.0)))
    }

    /// Workers per task: cpus divided by concurrency, at least one.
    #[must_use]
    pub fn workers(&self) -> Workers {
        let each = self.cpus.0.checked_div(u16::from(self.concurrency.0));
        Workers(each.unwrap_or(1).max(1))
    }
}

#[cfg(test)]
mod tests;
