//! Selection: the program's verdicts.

mod task_verdict;

use std::collections::BTreeMap;

use crate::request::prepared::PreparedRequest;
use crate::rules::datalog::PlanRules;

pub use task_verdict::TaskVerdict;

/// What selection decided.
pub(crate) struct SelectedTasks {
    /// Each planned task's verdict, in order of position.
    pub(crate) verdicts: Vec<(usize, TaskVerdict)>,
    /// Positions of the tasks that stay.
    pub(crate) kept: Vec<usize>,
}

impl SelectedTasks {
    /// Runs the program, reads its verdicts, then runs it on what is kept.
    pub(crate) fn solve_selection(
        prepared: &PreparedRequest<'_>,
    ) -> (Self, PlanRules) {
        let rules = PlanRules::from(prepared).run_to_fixpoint();
        let selected = Self::from(&rules);
        let rules = rules.with_kept(&selected.kept).run_to_fixpoint();
        (selected, rules)
    }
}

impl From<&PlanRules> for SelectedTasks {
    /// The program's verdicts, ordered by task id.
    fn from(rules: &PlanRules) -> Self {
        let ordered: BTreeMap<usize, TaskVerdict> =
            rules.task_verdict.iter().copied().collect();
        let verdicts: Vec<(usize, TaskVerdict)> = ordered.into_iter().collect();
        let kept = verdicts.iter().filter(|(_, verdict)| verdict.is_kept());
        Self {
            kept: kept.map(|(at, _)| *at).collect(),
            verdicts,
        }
    }
}
