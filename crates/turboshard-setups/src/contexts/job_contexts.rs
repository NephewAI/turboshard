//! This module holds the `needs` and `vars` contexts that the shard's job has
//! and that the `run` step cannot read itself.

use serde_json::{Map, Value};

use super::SetupContexts;

/// # Job Contexts
///
/// The `needs` and `vars` contexts of the shard's job, which the workflow
/// passes to the `run` step as `toJSON(needs)` and `toJSON(vars)`. Each is an
/// empty object until the workflow passes it.
#[derive(Debug, Clone, PartialEq)]
pub struct JobContexts {
    /// The `needs` context: the outputs and results of the jobs that this job
    /// needs, by job id.
    pub needs: Value,
    /// The `vars` context: the repository's, organization's and environment's
    /// variables, by name.
    pub vars: Value,
}

impl Default for JobContexts {
    fn default() -> Self {
        Self {
            needs: Value::Object(Map::new()),
            vars: Value::Object(Map::new()),
        }
    }
}

impl SetupContexts {
    /// # Job Contexts Setter
    ///
    /// Makes `needs` and `vars` in setup expressions read these.
    #[must_use]
    pub fn with_job_contexts(mut self, job: JobContexts) -> Self {
        self.job = job;
        self
    }
}
