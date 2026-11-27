//! Helpers that read facts the way the properties need.

use std::collections::BTreeSet;

use crate::rules::{Answers, CapIx, Facts, TaskIx};

impl Facts {
    /// Whether the cap is tagged on the task or a prerequisite it reaches.
    pub(super) fn traces(&self, task: TaskIx, cap: CapIx) -> bool {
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
    pub(super) fn shuffled(&self, turn: usize) -> Self {
        fn turned<T: Clone>(items: &[T], turn: usize) -> Vec<T> {
            let mut items = items.to_vec();
            let by = turn.checked_rem(items.len()).unwrap_or(0);
            items.rotate_left(by);
            items.reverse();
            items
        }
        Self {
            tasks: turned(&self.tasks, turn),
            tagged: turned(&self.tagged, turn),
            pinned: turned(&self.pinned, turn),
            missed: turned(&self.missed, turn),
            planned: turned(&self.planned, turn),
            packages: turned(&self.packages, turn),
            weights: turned(&self.weights, turn),
            threshold: self.threshold,
            hosts: turned(&self.hosts, turn),
            pools: turned(&self.pools, turn),
            has: turned(&self.has, turn),
            refuses: turned(&self.refuses, turn),
        }
    }

    /// The host capabilities a task needs.
    pub(super) fn host_needs(
        &self,
        answers: &Answers,
        task: TaskIx,
    ) -> BTreeSet<CapIx> {
        let needs = answers.needs.get(&task).into_iter().flatten();
        needs
            .filter(|cap| self.hosts.contains(cap))
            .copied()
            .collect()
    }
}
