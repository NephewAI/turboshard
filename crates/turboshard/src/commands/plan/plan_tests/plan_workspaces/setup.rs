//! Test code that holds the inputs and run id of one plan.

/// The inputs and the run id of one plan.
#[derive(Debug, Clone)]
pub(crate) struct PlanSetup {
    /// The id of the run.
    pub(super) run: u64,
    /// The inputs of the action other than `command`.
    pub(super) inputs: Vec<(String, String)>,
    /// Extra environment variables, such as the token of a pool.
    pub(super) vars: Vec<(String, String)>,
}

impl PlanSetup {
    /// Creates a plan of run `run` with default inputs.
    pub(crate) fn for_run(run: u64) -> Self {
        Self {
            run,
            inputs: Vec::new(),
            vars: Vec::new(),
        }
    }

    /// Copies the setup with one more input.
    #[must_use]
    pub(crate) fn with_input(mut self, name: &str, value: &str) -> Self {
        let pair = (String::from(name), String::from(value));
        self.inputs.push(pair);
        self
    }

    /// Copies the setup with one more environment variable.
    #[must_use]
    pub(crate) fn with_variable(mut self, name: &str, value: &str) -> Self {
        self.vars.push((name.to_owned(), value.to_owned()));
        self
    }
}
