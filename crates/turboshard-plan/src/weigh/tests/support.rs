//! What a weight should be, worked out from the rules alone.

use crate::task::{TaskKey, TurboTask};
use crate::weigh::{RuleIndex, TaskWeight, WeightSource};
use crate::weights::WeightRules;

impl WeightRules {
    /// The weight the first matching rule gives, else the default.
    pub(super) fn expected_weight(
        &self,
        id: &TaskKey,
        task: &TurboTask,
    ) -> TaskWeight {
        let rules = self.fallback.iter().enumerate();
        let first = rules
            .into_iter()
            .find(|(_, rule)| rule.matches_task(id, task));
        first.map_or_else(
            || TaskWeight {
                duration: self.default_seconds.into(),
                source: WeightSource::Default,
            },
            |(at, rule)| TaskWeight {
                duration: rule.seconds.into(),
                source: WeightSource::Fallback {
                    rule: RuleIndex(u16::try_from(at).unwrap_or(u16::MAX)),
                },
            },
        )
    }
}
