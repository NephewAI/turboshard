//! Which of the facts the newer-run query reads a run has.

use turboshard_plan::RunId;
use turboshard_setups::RunContext;

/// Which of six facts hold, as bits: five fields, and a blank head ref.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Given(pub(crate) u8);

impl Given {
    /// Whether bit `bit` is set.
    fn has(self, bit: u8) -> bool {
        self.0 & (1 << bit) != 0
    }

    /// Sets the run's fields to the facts that hold, and unsets the rest.
    pub(crate) fn apply(self, run: &mut RunContext) {
        let head = if self.has(5) { "" } else { "feat" };
        run.run_id = self.has(0).then_some(RunId(7));
        run.workflow_ref = self
            .has(1)
            .then(|| "o/r/.github/workflows/c.yml@r".to_owned());
        run.event_name = self.has(2).then(|| "push".to_owned());
        run.head_ref = self.has(3).then(|| head.to_owned());
        run.ref_name = self.has(4).then(|| "main".to_owned());
    }

    /// Whether a run, a workflow, an event and a branch can all be found.
    pub(crate) fn is_enough(self) -> bool {
        let branch = (self.has(3) && !self.has(5)) || self.has(4);
        self.has(0) && self.has(1) && self.has(2) && branch
    }
}
