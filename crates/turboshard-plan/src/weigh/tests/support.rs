//! What a weight should be, worked out from the rules alone.

use crate::task::{Task, TaskKey};
use crate::weigh::{RuleIndex, Weight, WeightSource};
use crate::weights::Weights;

impl Weights {
    /// The weight the first matching rule gives, else the default.
    pub(super) fn expected(&self, id: &TaskKey, task: &Task) -> Weight {
        let rules = self.fallback.iter().enumerate();
        let first = rules.into_iter().find(|(_, rule)| rule.matches(id, task));
        first.map_or_else(
            || Weight {
                duration: self.default_seconds.into(),
                source: WeightSource::Default,
            },
            |(at, rule)| Weight {
                duration: rule.seconds.into(),
                source: WeightSource::Fallback {
                    rule: RuleIndex(u16::try_from(at).unwrap_or(u16::MAX)),
                },
            },
        )
    }
}
