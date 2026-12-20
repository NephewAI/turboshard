//! The [`SelectedTasks`] type: the verdicts that selection gives.

mod task_verdict;

use std::collections::BTreeMap;

use crate::request::prepared::PreparedRequest;
use crate::rules::datalog::PlanRules;

pub use task_verdict::TaskVerdict;

/// The outcome of selection: a verdict for each planned task.
pub(crate) struct SelectedTasks {
    /// The verdict of each planned task, ordered by task position.
    pub(crate) verdicts: Vec<(usize, TaskVerdict)>,
    /// The positions of the tasks that a trace vouches for, whether or not the
    /// run leaves them out.
    pub(crate) traced: Vec<usize>,
}

impl SelectedTasks {
    /// Runs the program and reads its verdicts.
    pub(crate) fn solve_selection(
        prepared: &PreparedRequest<'_>,
    ) -> (Self, PlanRules) {
        let rules = PlanRules::from(prepared).run_to_fixpoint();
        (Self::from(&rules), rules)
    }
}

impl From<&PlanRules> for SelectedTasks {
    /// Reads the program's verdicts, ordered by task position.
    fn from(rules: &PlanRules) -> Self {
        let ordered: BTreeMap<usize, TaskVerdict> =
            rules.task_verdict.iter().copied().collect();
        Self {
            verdicts: ordered.into_iter().collect(),
            traced: rules.traced_task.iter().map(|(at,)| *at).collect(),
        }
    }
}
