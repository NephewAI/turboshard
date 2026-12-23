//! The config's `task-ram`, which says how much memory each task needs.

use std::collections::BTreeMap;
use std::num::NonZeroU8;

use bolero_generator::{TypeGenerator, ValueGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::failure::RateKey;
use crate::tasks::input::TaskKey;

/// # Memory Need
///
/// The whole gigabytes of memory a task needs at its peak. It must be above
/// zero, and it is 1 when left out.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(transparent)]
pub struct RamNeed(
    #[generator(
        produce::<u8>()
            .with()
            .bounds(0..16)
            .map_gen(|n| NonZeroU8::MIN.saturating_add(n))
    )]
    pub NonZeroU8,
);

impl Default for RamNeed {
    fn default() -> Self {
        Self(NonZeroU8::MIN)
    }
}

/// # Task Memory
///
/// The memory that each task needs, from the config's `task-ram`. A runner
/// starts a task only when it fits beside the running ones, and a task that
/// needs more than the whole runner runs alone. The most urgent task never lets
/// others pass while it waits for memory. A key is a task name or a
/// `package#task` id, which beats the name; `default` is the need of every task
/// that no key names.
///
/// # Examples
///
/// ```
/// use turboshard_plan::TaskRam;
///
/// let ram: TaskRam =
///     serde_json::from_str(r#"{"build": 4, "default": 2}"#).unwrap();
/// let need = |id: &str| ram.find_need(&id.parse().unwrap()).0.get();
/// assert_eq!((need("web#build"), need("web#test")), (4, 2));
/// ```
#[derive(
    Debug,
    Clone,
    Default,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
pub struct TaskRam {
    /// The gigabytes that a task no key names needs; 1 when left out.
    #[serde(default)]
    pub default: RamNeed,
    /// The gigabytes that the tasks each key names need.
    #[serde(flatten)]
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=3))]
    pub tasks: BTreeMap<RateKey, RamNeed>,
}

impl TaskRam {
    /// # Find Memory Need
    ///
    /// Returns the memory the task needs: its id's, else its name's, else the
    /// default.
    #[must_use]
    pub fn find_need(&self, id: &TaskKey) -> RamNeed {
        let by_id = self.tasks.get(&RateKey::Id(id.clone()));
        let by_name = self.tasks.get(&RateKey::Task(id.task.clone()));
        by_id.or(by_name).copied().unwrap_or(self.default)
    }
}

#[cfg(test)]
mod task_ram_tests;
