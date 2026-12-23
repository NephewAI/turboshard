//! The weight of each task: a recorded duration, a name mean, the first
//! matching fallback rule or the default, shared out among a batch.

use std::collections::BTreeMap;
use std::time::Duration;

use super::PreparedRequest;
use crate::duration::average_over;
use crate::names::TaskName;
use crate::tasks::input::{TaskKey, TurboTask};
use crate::tasks::weight::{RuleIndex, TaskWeight, WeightSource};

/// The recorded durations of the tasks that share a name, summed and counted.
#[derive(Default)]
struct RecordedTotal {
    /// The sum of the durations, which stops at the largest `Duration`.
    sum: Duration,
    /// The number of tasks that have a recorded duration.
    count: usize,
}

/// The recorded totals of the request's tasks, by task name.
struct NameMeans<'a>(BTreeMap<&'a TaskName, RecordedTotal>);

impl<'a> NameMeans<'a> {
    /// Totals the recorded duration of every task of the request by name.
    fn from_recorded(prepared: &PreparedRequest<'a>) -> Self {
        let recorded = prepared.tasks.iter().filter_map(|(id, _)| {
            let record = prepared.request.durations.get(id)?;
            Some((&id.task, record.normalize_for(&prepared.request.pools)))
        });
        Self(
            recorded.fold(BTreeMap::new(), |mut totals, (name, duration)| {
                let total: &mut RecordedTotal = totals.entry(name).or_default();
                total.sum = total.sum.saturating_add(duration);
                total.count = total.count.saturating_add(1);
                totals
            }),
        )
    }

    /// Returns the mean of the recorded durations of the tasks that share the
    /// task's name.
    fn find_mean_weight(&self, id: &TaskKey) -> Option<TaskWeight> {
        let total = self.0.get(&id.task)?;
        Some(TaskWeight {
            duration: average_over(total.sum, total.count),
            source: WeightSource::NameMean {
                task: id.task.clone(),
            },
        })
    }
}

impl PreparedRequest<'_> {
    /// Weighs every task, in task order.
    pub(super) fn weigh_tasks(&self) -> Vec<TaskWeight> {
        let means = NameMeans::from_recorded(self);
        let tasks = self.tasks.iter();
        tasks
            .map(|(id, task)| {
                self.share_batch(id, self.weigh_task(&means, id, task))
            })
            .collect()
    }

    /// Weighs one task by the first source that has an answer.
    fn weigh_task(
        &self,
        means: &NameMeans<'_>,
        id: &TaskKey,
        task: &TurboTask,
    ) -> TaskWeight {
        self.find_recorded_weight(id)
            .or_else(|| means.find_mean_weight(id))
            .or_else(|| self.find_fallback_weight(id, task))
            .unwrap_or(TaskWeight {
                duration: self.request.weights.default_seconds,
                source: WeightSource::Default,
            })
    }

    /// Returns the task's share of `weight` when tasks of its name run in
    /// batches, since turbo times each member as long as its whole batch.
    fn share_batch(&self, id: &TaskKey, weight: TaskWeight) -> TaskWeight {
        let batch = self.request.batch.find_definition(&id.task);
        let duration = batch.map_or(weight.duration, |batch| {
            let members = u16::from(batch.max_members);
            average_over(weight.duration, usize::from(members))
        });
        TaskWeight { duration, ..weight }
    }

    /// Returns the duration that the cache recorded for the task itself.
    fn find_recorded_weight(&self, id: &TaskKey) -> Option<TaskWeight> {
        self.request.durations.get(id).map(|record| TaskWeight {
            duration: record.normalize_for(&self.request.pools),
            source: WeightSource::Cache {
                hash: record.hash.clone(),
                run: record.run,
            },
        })
    }

    /// Returns the weight of the first fallback rule that matches the task.
    fn find_fallback_weight(
        &self,
        id: &TaskKey,
        task: &TurboTask,
    ) -> Option<TaskWeight> {
        let rules = self.request.weights.fallback.iter().zip(0u16..);
        let mut hits = rules.filter(|(rule, _)| rule.matches_task(id, task));
        hits.next().map(|(rule, at)| TaskWeight {
            duration: rule.seconds,
            source: WeightSource::Fallback {
                rule: RuleIndex(at),
            },
        })
    }
}
