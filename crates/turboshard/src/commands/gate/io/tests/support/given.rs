//! Which of the facts the newer-run query reads a run has.

use turboshard_plan::RunId;
use turboshard_setups::RunContext;

/// Which of six facts hold, as bits: five fields, and a blank head ref.
#[derive(Debug, Clone, Copy)]
pub(crate) struct RunFacts(pub(crate) u8);

impl RunFacts {
    /// Whether bit `bit` is set.
    fn has_fact(self, bit: u8) -> bool {
        self.0 & (1 << bit) != 0
    }

    /// Sets the run's fields to the facts that hold, and unsets the rest.
    pub(crate) fn apply_to_run(self, run: &mut RunContext) {
        let head = if self.has_fact(5) { "" } else { "feat" };
        run.run_id = self.has_fact(0).then_some(RunId(7));
        run.workflow_ref = self
            .has_fact(1)
            .then(|| "o/r/.github/workflows/c.yml@r".to_owned());
        run.event_name = self.has_fact(2).then(|| "push".to_owned());
        run.head_ref = self.has_fact(3).then(|| head.to_owned());
        run.ref_name = self.has_fact(4).then(|| "main".to_owned());
    }

    /// Whether a run, a workflow, an event and a branch can all be found.
    pub(crate) fn is_enough(self) -> bool {
        let branch =
            (self.has_fact(3) && !self.has_fact(5)) || self.has_fact(4);
        self.has_fact(0) && self.has_fact(1) && self.has_fact(2) && branch
    }
}
