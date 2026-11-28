//! Helpers that read facts the way the properties need.

use std::collections::BTreeSet;

use crate::rules::{CapIx, RuleAnswers, RuleFacts, TaskIx};

impl RuleFacts {
    /// Whether the cap is tagged on the task or a prerequisite it reaches.
    pub(super) fn traces_to_tag(&self, task: TaskIx, cap: CapIx) -> bool {
        let mut seen = BTreeSet::new();
        let mut stack = vec![task];
        while let Some(at) = stack.pop() {
            if !seen.insert(at) {
                continue;
            }
            if self.tagged.contains(&(at, cap)) {
                return true;
            }
            stack.extend(
                self.missed
                    .iter()
                    .filter(|(from, _)| *from == at)
                    .map(|(_, to)| *to),
            );
        }
        false
    }

    /// The same facts with every list rotated and reversed.
    pub(super) fn shuffle_lists(&self, turn: usize) -> Self {
        fn rotate_list<T: Clone>(items: &[T], turn: usize) -> Vec<T> {
            let mut items = items.to_vec();
            let by = turn.checked_rem(items.len()).unwrap_or(0);
            items.rotate_left(by);
            items.reverse();
            items
        }
        Self {
            tasks: rotate_list(&self.tasks, turn),
            tagged: rotate_list(&self.tagged, turn),
            pinned: rotate_list(&self.pinned, turn),
            missed: rotate_list(&self.missed, turn),
            planned: rotate_list(&self.planned, turn),
            packages: rotate_list(&self.packages, turn),
            weights: rotate_list(&self.weights, turn),
            threshold: self.threshold,
            hosts: rotate_list(&self.hosts, turn),
            pools: rotate_list(&self.pools, turn),
            has: rotate_list(&self.has, turn),
            refuses: rotate_list(&self.refuses, turn),
        }
    }

    /// The host capabilities a task needs.
    pub(super) fn host_needs(
        &self,
        answers: &RuleAnswers,
        task: TaskIx,
    ) -> BTreeSet<CapIx> {
        let needs = answers.needs.get(&task).into_iter().flatten();
        needs
            .filter(|cap| self.hosts.contains(cap))
            .copied()
            .collect()
    }
}
