//! How much work of each kind the plan still runs.

use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::time::Duration;

use turboshard_plan::{ShardPlan, TaskName};

/// How many names of tasks the log lists.
const MOST_NAMES: usize = 8;

/// The tasks of one name that the plan runs.
#[derive(Debug, Default)]
pub(super) struct KeptTasks {
    /// How many there are.
    count: usize,
    /// Their planned time together.
    time: Duration,
}

impl KeptTasks {
    /// Words how many tasks of each name `plan` runs and their time, the
    /// longest first; `None` when it runs none.
    pub(super) fn describe_plan(plan: &ShardPlan) -> Option<String> {
        let names: BTreeMap<&TaskName, Self> =
            plan.tasks.iter().fold(BTreeMap::new(), |mut names, task| {
                let kept: &mut Self = names.entry(&task.id.task).or_default();
                kept.count = kept.count.saturating_add(1);
                kept.time = kept.time.saturating_add(task.weight.duration);
                names
            });
        let mut kept: Vec<_> = names.into_iter().collect();
        kept.sort_by_key(|(_, kept)| Reverse(kept.time));
        let words: Vec<String> = kept
            .iter()
            .take(MOST_NAMES)
            .map(|(name, Self { count, time })| {
                format!("{} {count} ({} s)", name.0, time.as_secs())
            })
            .collect();
        (!words.is_empty())
            .then(|| format!("traces: still run: {}", words.join(", ")))
    }
}
