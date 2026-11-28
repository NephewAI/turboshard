//! Which pairs of tasks may share a unit.

use std::collections::BTreeSet;

use crate::rules::{PackageIx, RuleAnswers, RuleFacts, TaskIx};

impl RuleFacts {
    /// The packages a task belongs to.
    fn packages_of(&self, task: TaskIx) -> BTreeSet<PackageIx> {
        self.packages
            .iter()
            .filter(|(at, _)| *at == task)
            .map(|(_, package)| *package)
            .collect()
    }

    /// Whether a prerequisite is heavier than the threshold.
    fn is_heavy(&self, prerequisite: TaskIx) -> bool {
        let weights = self.weights.iter();
        let mut weight = weights
            .filter(|(at, _)| *at == prerequisite)
            .map(|(_, ms)| *ms);
        self.threshold
            .is_some_and(|limit| weight.any(|ms| ms > limit))
    }

    /// Whether both tasks missed the same heavy prerequisite.
    fn share_a_heavy_prerequisite(
        &self,
        first: TaskIx,
        second: TaskIx,
    ) -> bool {
        self.missed.iter().any(|(task, prerequisite)| {
            *task == first
                && self.missed.contains(&(second, *prerequisite))
                && self.is_heavy(*prerequisite)
        })
    }

    /// Whether one plans the other, and they share a package.
    fn share_a_package(&self, first: TaskIx, second: TaskIx) -> bool {
        self.planned.contains(&(first, second))
            && !self
                .packages_of(first)
                .is_disjoint(&self.packages_of(second))
    }

    /// Whether two tasks may share a unit: a package or a heavy prerequisite.
    pub(super) fn may_join(
        &self,
        answers: &RuleAnswers,
        first: TaskIx,
        second: TaskIx,
    ) -> bool {
        let together = self.share_a_package(first, second)
            || self.share_a_heavy_prerequisite(first, second);
        let alike =
            self.host_needs(answers, first) == self.host_needs(answers, second);
        together && alike
    }
}
