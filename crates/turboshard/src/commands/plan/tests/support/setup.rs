//! One plan's inputs.

/// One plan's inputs and run id.
#[derive(Debug, Clone)]
pub(in crate::commands::plan::tests) struct Setup {
    /// The run id.
    pub(super) run: u64,
    /// The action's inputs besides `command`.
    pub(super) inputs: Vec<(String, String)>,
    /// Extra environment variables, such as a pool's token.
    pub(super) vars: Vec<(String, String)>,
}

impl Setup {
    /// A plan of run `run` with default inputs.
    pub(in crate::commands::plan::tests) fn run(run: u64) -> Self {
        Self {
            run,
            inputs: Vec::new(),
            vars: Vec::new(),
        }
    }

    /// The same with one more input.
    #[must_use]
    pub(in crate::commands::plan::tests) fn input(
        mut self,
        name: &str,
        value: &str,
    ) -> Self {
        let pair = (String::from(name), String::from(value));
        self.inputs.push(pair);
        self
    }

    /// The same with one more environment variable.
    #[must_use]
    pub(in crate::commands::plan::tests) fn var(
        mut self,
        name: &str,
        value: &str,
    ) -> Self {
        self.vars.push((name.to_owned(), value.to_owned()));
        self
    }
}
