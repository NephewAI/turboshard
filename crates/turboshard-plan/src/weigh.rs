//! Weights: a recorded duration, the mean for a name, a fallback, the default.

mod weight;

use std::collections::BTreeMap;

use crate::cache::RecordedDuration;
use crate::names::TaskName;
use crate::task::{TaskKey, TurboTask};
use crate::time::DurationMillis;
use crate::weights::WeightRules;

pub use weight::{RuleIndex, TaskWeight, WeightSource};

/// Recorded time of a task name, and how many tasks it covers.
type NameSum = (DurationMillis, u64);

/// Weighs every task of a request.
pub(crate) struct TaskWeigher<'a> {
    /// The recorded durations, by task.
    durations: &'a BTreeMap<TaskKey, RecordedDuration>,
    /// The fallback rules and the default.
    weights: &'a WeightRules,
    /// Mean recorded duration of each task name.
    means: BTreeMap<&'a TaskName, DurationMillis>,
}

impl<'a> TaskWeigher<'a> {
    /// Computes each task name's mean over the tasks with a recorded duration.
    pub(crate) fn new(
        tasks: &'a BTreeMap<TaskKey, TurboTask>,
        durations: &'a BTreeMap<TaskKey, RecordedDuration>,
        weights: &'a WeightRules,
    ) -> Self {
        let recorded = tasks
            .keys()
            .filter_map(|id| Some((&id.task, durations.get(id)?)));
        let sums = recorded.fold(
            BTreeMap::<&TaskName, NameSum>::new(),
            |mut sums, (name, recorded)| {
                let (sum, count) = sums.entry(name).or_default();
                *sum = sum.saturating_plus(recorded.duration);
                *count = count.saturating_add(1);
                sums
            },
        );
        let means = sums
            .into_iter()
            .map(|(name, (sum, count))| {
                let half = count.checked_div(2).unwrap_or(0);
                let mean = sum.0.saturating_add(half).checked_div(count);
                (name, DurationMillis(mean.unwrap_or(0)))
            })
            .collect();
        Self {
            durations,
            weights,
            means,
        }
    }

    /// The task's weight, by the first rule that applies.
    pub(crate) fn weigh_task(
        &self,
        id: &TaskKey,
        task: &TurboTask,
    ) -> TaskWeight {
        let cached = self.durations.get(id).map(|recorded| TaskWeight {
            duration: recorded.duration,
            source: WeightSource::Cache {
                hash: recorded.hash.clone(),
                run: recorded.run,
            },
        });
        let mean = || {
            self.means.get(&id.task).map(|mean| TaskWeight {
                duration: *mean,
                source: WeightSource::NameMean {
                    task: id.task.clone(),
                },
            })
        };
        cached
            .or_else(mean)
            .unwrap_or_else(|| self.fallback_weight(id, task))
    }

    /// The first matching fallback rule, else the default.
    fn fallback_weight(&self, id: &TaskKey, task: &TurboTask) -> TaskWeight {
        let rules = self.weights.fallback.iter().enumerate();
        let first = rules
            .into_iter()
            .find(|(_, rule)| rule.matches_task(id, task));
        first.map_or_else(
            || TaskWeight {
                duration: self.weights.default_seconds.into(),
                source: WeightSource::Default,
            },
            |(position, rule)| TaskWeight {
                duration: rule.seconds.into(),
                source: WeightSource::Fallback {
                    rule: RuleIndex(
                        u16::try_from(position).unwrap_or(u16::MAX),
                    ),
                },
            },
        )
    }
}

#[cfg(test)]
mod tests;
