//! One plan's inputs.

use crate::environment::{InputName, InputValue};

/// One plan's inputs, run id and whether GitHub is reachable.
#[derive(Debug, Clone)]
pub(in crate::commands::plan::tests) struct Setup {
    /// The run id.
    pub(super) run: u64,
    /// The action's inputs besides `command`.
    pub(super) inputs: Vec<(InputName, InputValue)>,
    /// Whether `GITHUB_*` points at the mock.
    pub(super) github: bool,
    /// Whether the workspace is set.
    pub(super) workspace: bool,
}

impl Setup {
    /// A plan of run `run` with default inputs and no GitHub.
    pub(in crate::commands::plan::tests) fn run(run: u64) -> Self {
        Self {
            run,
            inputs: Vec::new(),
            github: false,
            workspace: true,
        }
    }

    /// The same with one more input.
    #[must_use]
    pub(in crate::commands::plan::tests) fn input(
        mut self,
        name: &str,
        value: &str,
    ) -> Self {
        let pair = (InputName::from(name), InputValue::from(value));
        self.inputs.push(pair);
        self
    }

    /// The same with no workspace set.
    #[must_use]
    pub(in crate::commands::plan::tests) fn without_workspace(
        mut self,
    ) -> Self {
        self.workspace = false;
        self
    }

    /// The same with GitHub reachable.
    #[must_use]
    pub(in crate::commands::plan::tests) fn with_github(mut self) -> Self {
        self.github = true;
        self
    }
}
