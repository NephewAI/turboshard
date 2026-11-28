//! Which of the variables the newer-run query reads a step has set.

use crate::environment::{VarName, VarValue};

/// Which of six facts hold, as bits: five variables, and a blank head ref.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Given(pub(crate) u8);

/// The variables a bit stands for, and their values.
const VARIABLES: [(&str, &str); 5] = [
    ("GITHUB_RUN_ID", "7"),
    ("GITHUB_WORKFLOW_REF", "o/r/.github/workflows/c.yml@r"),
    ("GITHUB_EVENT_NAME", "push"),
    ("GITHUB_HEAD_REF", "feat"),
    ("GITHUB_REF_NAME", "main"),
];

impl Given {
    /// Whether bit `bit` is set.
    fn has(self, bit: u8) -> bool {
        self.0 & (1 << bit) != 0
    }

    /// The variables set; the head ref is blank when the sixth bit says so.
    pub(crate) fn pairs(self) -> Vec<(VarName, VarValue)> {
        let set = VARIABLES.iter().zip(0..);
        let set = set.filter(|(_, bit)| self.has(*bit));
        set.map(|((name, value), bit)| {
            let blank = bit == 3 && self.has(5);
            let value = if blank { "" } else { value };
            (VarName::from(*name), VarValue::from(value))
        })
        .collect()
    }

    /// Whether a run, a workflow, an event and a branch can all be found.
    pub(crate) fn is_enough(self) -> bool {
        let branch = (self.has(3) && !self.has(5)) || self.has(4);
        self.has(0) && self.has(1) && self.has(2) && branch
    }
}
