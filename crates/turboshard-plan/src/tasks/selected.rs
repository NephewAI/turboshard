//! The [`SelectedTasks`] type: the verdicts that selection gives and the tasks
//! that stay.

mod task_verdict;

use std::collections::BTreeMap;

use crate::request::prepared::PreparedRequest;
use crate::rules::datalog::PlanRules;

pub use task_verdict::TaskVerdict;

/// The outcome of selection: a verdict for each planned task and the positions
/// of the kept tasks.
pub(crate) struct SelectedTasks {
    /// The verdict of each planned task, ordered by task position.
    pub(crate) verdicts: Vec<(usize, TaskVerdict)>,
    /// The positions of the tasks that stay in the plan.
    pub(crate) kept: Vec<usize>,
}

impl SelectedTasks {
    /// Runs the program, reads its verdicts, then runs it again with the kept
    /// tasks.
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
    /// Reads the program's verdicts, ordered by task position.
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
