//! A pool's shard profile: how big a runner is and how fast it works.

mod positive_numbers;
mod runner_speed;

use std::num::NonZeroU16;

use bolero_generator::TypeGenerator;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub use positive_numbers::{
    CpuCount, NotPositiveError, RamPerCpu, TaskConcurrency,
};
pub use runner_speed::{BadSpeedError, RunnerSpeed};

/// The size and speed of one runner of a pool.
///
/// # Examples
///
/// ```
/// use turboshard_plan::{TaskConcurrency, CpuCount, ShardProfile};
///
/// let profile: ShardProfile = serde_json::from_str(r#"{"cpus": 8}"#).unwrap();
/// assert_eq!(profile.cpus, CpuCount::try_from(8).unwrap());
/// assert_eq!(profile.concurrency, TaskConcurrency::default());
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
    Default,
    TypeGenerator,
)]
#[serde(rename_all = "kebab-case", deny_unknown_fields, default)]
pub struct ShardProfile {
    /// Vcpus of a runner; 2 by default.
    pub cpus: CpuCount,
    /// Gigabytes of memory per vcpu; 4 by default.
    pub ram_per_cpu: RamPerCpu,
    /// Tasks a runner runs at once; 2 by default.
    pub concurrency: TaskConcurrency,
    /// Relative speed; 1.0 by default.
    pub speed: RunnerSpeed,
}

/// Gigabytes of memory of one runner: cpus times ram-per-cpu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RunnerRam(pub u32);

/// Test-runner workers per task: cpus over concurrency, at least one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TaskWorkers(pub u16);

impl ShardProfile {
    /// Memory of one runner.
    #[must_use]
    pub fn runner_ram(&self) -> RunnerRam {
        RunnerRam(
            u32::from(self.cpus.as_number().get())
                .saturating_mul(u32::from(self.ram_per_cpu.as_number().get())),
        )
    }

    /// Workers per task: cpus divided by concurrency, at least one.
    #[must_use]
    pub fn task_workers(&self) -> TaskWorkers {
        let each = self.cpus.as_number().get()
            / NonZeroU16::from(self.concurrency.as_number());
        TaskWorkers(each.max(1))
    }
}

#[cfg(test)]
mod tests;
