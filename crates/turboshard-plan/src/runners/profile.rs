//! The [`ShardProfile`] type, which describes how big one runner of a pool is
//! and how many tasks it runs at once.

mod positive_numbers;
mod shared_speed;
mod time_factor;

use std::num::{NonZeroU8, NonZeroU16};

use bolero_generator::TypeGenerator;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub use positive_numbers::{CpuCount, RamPerCpu, TaskConcurrency};
pub use shared_speed::SharedSpeed;
pub use time_factor::{TimeFactor, TimeFactorError};

/// The gigabytes of a runner's memory that its tasks leave to the system, the
/// runner's own programs and the services that setups start.
const RESERVED_RAM: u32 = 1;

/// # Shard Profile
///
/// The size of one runner of a pool: its vcpus, its memory per vcpu, how many
/// tasks it runs at once and how fast they run together. Every key is
/// optional and falls back to its default.
///
/// # Examples
///
/// ```
/// use turboshard_plan::{TaskConcurrency, CpuCount, ShardProfile};
///
/// let profile: ShardProfile = serde_json::from_str(r#"{"cpus": 8}"#).unwrap();
/// assert_eq!(profile.cpus, serde_json::from_str::<CpuCount>("8").unwrap());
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
    /// The vcpus of one runner. The default is 2.
    pub cpus: CpuCount,
    /// The gigabytes of memory per vcpu. The default is 4.
    pub ram_per_cpu: RamPerCpu,
    /// The number of tasks that a runner runs at once, which is turbo's
    /// `--concurrency`. The default is 2.
    pub concurrency: TaskConcurrency,
    /// The percent of its solo speed that a task keeps while the runner runs
    /// `concurrency` tasks at once, from 1 to 100. A concurrency of 1 ignores
    /// it. The default is 70.
    pub shared_speed: SharedSpeed,
    /// How many times a recorded duration a task takes on the pool, from 0.1 to
    /// 10. The default is 1.0.
    pub time_factor: TimeFactor,
}

/// # Runner Memory
///
/// Memory of one runner in whole gigabytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RunnerRam(pub u32);

/// # Task Workers
///
/// The number of test-runner workers that each task gets, which is the vcpus
/// divided by the concurrency, and at least one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TaskWorkers(pub u16);

impl ShardProfile {
    /// # Runner Memory Size
    ///
    /// Returns the memory of one runner in gigabytes, which is its vcpus times
    /// its memory per vcpu.
    #[must_use]
    pub fn runner_ram(&self) -> RunnerRam {
        RunnerRam(
            u32::from(u16::from(self.cpus))
                .saturating_mul(u32::from(u16::from(self.ram_per_cpu))),
        )
    }

    /// # Memory For Tasks
    ///
    /// Returns the gigabytes that the tasks of one runner can hold together,
    /// which is all of its memory but one, and at least one.
    #[must_use]
    pub fn shared_ram(&self) -> RunnerRam {
        let left = self.runner_ram().0.saturating_sub(RESERVED_RAM);
        RunnerRam(left.max(1))
    }

    /// # Workers Per Task
    ///
    /// Returns the vcpus divided by the concurrency, and at least one.
    #[must_use]
    pub fn task_workers(&self) -> TaskWorkers {
        let each = u16::from(self.cpus)
            / NonZeroU16::from(NonZeroU8::from(self.concurrency));
        TaskWorkers(each.max(1))
    }

    /// Returns the work a full runner does, in percent of one task that runs
    /// alone: the concurrency times the speed each task keeps.
    pub(crate) fn measure_throughput(&self) -> u16 {
        let lanes = u16::from(u8::from(self.concurrency));
        lanes.saturating_mul(self.lane_speed())
    }

    /// Returns the percent of its solo speed that a task keeps on a full
    /// runner, which is all of it on a runner that runs one task at a time.
    pub(crate) fn lane_speed(&self) -> u16 {
        if u8::from(self.concurrency) == 1 {
            100
        } else {
            u8::from(self.shared_speed).into()
        }
    }
}

#[cfg(test)]
mod profile_tests;
