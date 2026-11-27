//! Weights: a recorded duration, the mean for a name, a fallback, the default.

mod weight;

use std::collections::BTreeMap;

use crate::cache::Recorded;
use crate::names::TaskName;
use crate::task::{Task, TaskKey};
use crate::time::Milliseconds;
use crate::weights::Weights;

pub use weight::{RuleIndex, Weight, WeightSource};

/// Recorded time of a task name, and how many tasks it covers.
type Sum = (Milliseconds, u64);

/// Weighs every task of a request.
pub(crate) struct Weigher<'a> {
    /// The recorded durations, by task.
    durations: &'a BTreeMap<TaskKey, Recorded>,
    /// The fallback rules and the default.
    weights: &'a Weights,
    /// Mean recorded duration of each task name.
    means: BTreeMap<&'a TaskName, Milliseconds>,
}

impl<'a> Weigher<'a> {
    /// Computes each task name's mean over the tasks with a recorded duration.
    pub(crate) fn new(
        tasks: &'a BTreeMap<TaskKey, Task>,
        durations: &'a BTreeMap<TaskKey, Recorded>,
        weights: &'a Weights,
    ) -> Self {
        let mut sums: BTreeMap<&TaskName, Sum> = BTreeMap::new();
        for id in tasks.keys() {
            if let Some(recorded) = durations.get(id) {
                let (sum, count) = sums.entry(&id.task).or_default();
                *sum = sum.plus(recorded.duration);
                *count = count.saturating_add(1);
            }
        }
        let means = sums
            .into_iter()
            .map(|(name, (sum, count))| {
                let half = count.checked_div(2).unwrap_or(0);
                let mean = sum.0.saturating_add(half).checked_div(count);
                (name, Milliseconds(mean.unwrap_or(0)))
            })
            .collect();
        Self {
            durations,
            weights,
            means,
        }
    }

    /// The task's weight, by the first rule that applies.
    pub(crate) fn weigh(&self, id: &TaskKey, task: &Task) -> Weight {
        if let Some(recorded) = self.durations.get(id) {
            let source = WeightSource::Cache {
                hash: recorded.hash.clone(),
                run: recorded.run,
            };
            return Weight {
                duration: recorded.duration,
                source,
            };
        }
        if let Some(mean) = self.means.get(&id.task) {
            let source = WeightSource::NameMean {
                task: id.task.clone(),
            };
            return Weight {
                duration: *mean,
                source,
            };
        }
        self.fallback(id, task)
    }

    /// The first matching fallback rule, else the default.
    fn fallback(&self, id: &TaskKey, task: &Task) -> Weight {
        let rules = self.weights.fallback.iter().enumerate();
        let first = rules.into_iter().find(|(_, rule)| rule.matches(id, task));
        if let Some((position, rule)) = first {
            let rule_index =
                RuleIndex(u16::try_from(position).unwrap_or(u16::MAX));
            let source = WeightSource::Fallback { rule: rule_index };
            return Weight {
                duration: rule.seconds.into(),
                source,
            };
        }
        let duration = self.weights.default_seconds.into();
        Weight {
            duration,
            source: WeightSource::Default,
        }
    }
}

#[cfg(test)]
mod tests;
