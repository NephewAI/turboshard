//! Selection: the program's verdicts, sampled.

mod verdict;

use std::collections::BTreeMap;

use crate::cache::TaskSample;
use crate::prepared::PreparedRequest;
use crate::rules::PlanRules;

pub use verdict::TaskVerdict;

/// What selection decided.
pub(crate) struct SelectedTasks {
    /// Each planned task's verdict, in order of position.
    pub(crate) verdicts: Vec<(usize, TaskVerdict)>,
    /// Positions of the tasks that stay.
    pub(crate) kept: Vec<usize>,
}

impl SelectedTasks {
    /// Runs the program, samples its verdicts, then runs it on what is kept.
    pub(crate) fn solve_selection(
        prepared: &PreparedRequest<'_>,
    ) -> (Self, PlanRules) {
        let rules = PlanRules::from_request(prepared).run_to_fixpoint();
        let selected = Self::sample_verdicts(&rules, prepared.request.sample);
        let rules = rules.with_kept(&selected.kept).run_to_fixpoint();
        (selected, rules)
    }

    /// Drops all but every nth task the program kept, in order of id.
    fn sample_verdicts(rules: &PlanRules, sample: TaskSample) -> Self {
        let every = sample.step_size();
        let ordered: BTreeMap<usize, TaskVerdict> =
            rules.task_verdict.iter().copied().collect();
        let verdicts: Vec<(usize, TaskVerdict)> = ordered
            .into_iter()
            .scan(0usize, |candidates, (at, verdict)| {
                let counted = verdict.is_kept();
                let skipped = counted && *candidates % every != 0;
                *candidates = candidates.saturating_add(usize::from(counted));
                let sampled = if skipped {
                    TaskVerdict::SampledOut
                } else {
                    verdict
                };
                Some((at, sampled))
            })
            .collect();
        let kept = verdicts.iter().filter(|(_, verdict)| verdict.is_kept());
        Self {
            kept: kept.map(|(at, _)| *at).collect(),
            verdicts,
        }
    }
}
