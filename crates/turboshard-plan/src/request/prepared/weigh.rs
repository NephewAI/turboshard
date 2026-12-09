//! The weight of each task: a recorded duration, a name mean, the first
//! matching fallback rule or the default.

use std::time::Duration;

use super::PreparedRequest;
use crate::duration::{average_over, sum_saturating};
use crate::tasks::input::{TaskKey, TurboTask};
use crate::tasks::weight::{RuleIndex, TaskWeight, WeightSource};

impl PreparedRequest<'_> {
    /// Weighs every task, in task order.
    pub(super) fn weigh_tasks(&self) -> Vec<TaskWeight> {
        let tasks = self.tasks.iter();
        tasks.map(|(id, task)| self.weigh_task(id, task)).collect()
    }

    /// Weighs one task by the first source that has an answer.
    fn weigh_task(&self, id: &TaskKey, task: &TurboTask) -> TaskWeight {
        self.find_recorded_weight(id)
            .or_else(|| self.find_name_mean_weight(id))
            .or_else(|| self.find_fallback_weight(id, task))
            .unwrap_or(TaskWeight {
                duration: self.request.weights.default_seconds,
                source: WeightSource::Default,
            })
    }

    /// Returns the duration that the cache recorded for the task itself.
    fn find_recorded_weight(&self, id: &TaskKey) -> Option<TaskWeight> {
        self.request.durations.get(id).map(|record| TaskWeight {
            duration: record.duration,
            source: WeightSource::Cache {
                hash: record.hash.clone(),
                run: record.run,
            },
        })
    }

    /// Returns the mean of the recorded durations of the tasks with the same
    /// name.
    fn find_name_mean_weight(&self, id: &TaskKey) -> Option<TaskWeight> {
        let same = self.tasks.iter().filter(|(other, _)| other.task == id.task);
        let recorded = same
            .filter_map(|(other, _)| self.request.durations.get(other))
            .map(|record| record.duration);
        let times: Vec<Duration> = recorded.collect();
        (!times.is_empty()).then(|| TaskWeight {
            duration: average_over(
                sum_saturating(times.iter().copied()),
                times.len(),
            ),
            source: WeightSource::NameMean {
                task: id.task.clone(),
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
