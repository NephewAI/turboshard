//! The config's `failure-rates` and `failure-threshold`, which decide the ready
//! tasks that start before the rest.

mod probability;
mod rate_key;

use std::collections::BTreeMap;
use std::time::Duration;

use bolero_generator::{TypeGenerator, ValueGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_with::{DurationSeconds, serde_as};

use crate::shards::matrix::TaskPromotion;
use crate::tasks::input::TaskKey;

pub use probability::{FailureProbability, FailureProbabilityError};
pub use rate_key::RateKey;

/// # Failure Rates
///
/// The chance that each task fails, from the config's `failure-rates`. A key is
/// a task name or a `package#task` id, which beats the name; `default` is the
/// chance of every task that no key names.
///
/// # Examples
///
/// ```
/// use turboshard_plan::FailureRates;
///
/// let rates: FailureRates = serde_json::from_str(
///     r#"{"check:migration-fork": 0.188, "default": 0.001}"#,
/// ).unwrap();
/// assert_eq!(rates.tasks.len(), 1);
/// ```
#[derive(
    Debug,
    Clone,
    Default,
    PartialEq,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
pub struct FailureRates {
    /// The chance of a task that no key names; 0.001 when left out.
    #[serde(default)]
    pub default: FailureProbability,
    /// The chance of the tasks that each key names.
    #[serde(flatten)]
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=3))]
    pub tasks: BTreeMap<RateKey, FailureProbability>,
}

/// # Failure Threshold
///
/// The cost per failure, in whole seconds, under which a task starts
/// before the others. A task's cost per failure is its expected duration
/// divided by its failure probability. 0, which is the default, starts none
/// first.
#[serde_as]
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(transparent)]
pub struct FailureThreshold(
    #[serde_as(as = "DurationSeconds")]
    #[generator((0..700_000u64).map_gen(Duration::from_secs))]
    pub Duration,
);

impl FailureRates {
    /// # Find Probability
    ///
    /// Returns the chance that the task fails: its id's rate, else its name's,
    /// else the default.
    #[must_use]
    pub fn find_probability(&self, id: &TaskKey) -> FailureProbability {
        let by_id = self.tasks.get(&RateKey::Id(id.clone()));
        let by_name = self.tasks.get(&RateKey::Task(id.task.clone()));
        by_id.or(by_name).copied().unwrap_or(self.default)
    }

    /// # Decide Promotion
    ///
    /// Promotes a task whose
    /// duration over its failure probability is under the threshold.
    #[must_use]
    pub fn decide_promotion(
        &self,
        id: &TaskKey,
        duration: Duration,
        threshold: FailureThreshold,
    ) -> TaskPromotion {
        let chance = self.find_probability(id);
        let costs_less = !chance.is_cost_at_least(duration, threshold.0);
        TaskPromotion::from(costs_less)
    }
}

#[cfg(test)]
mod failure_tests;
