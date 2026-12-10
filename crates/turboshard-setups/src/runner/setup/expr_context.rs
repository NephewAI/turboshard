//! This module builds what the expressions of a step read.

use std::sync::Arc;

use serde_json::json;

use crate::expr::{ConditionStatus, ExprContext};
use crate::runner::{SetupRun, SharedSetupState, StepFrame};

impl SetupRun {
    /// Builds what the expressions at `frame` read, judging `success()` by
    /// `status`.
    pub(crate) fn build_expr_context(
        &self,
        frame: &StepFrame,
        status: ConditionStatus,
    ) -> ExprContext {
        let effects = SharedSetupState::lock_cell(&self.scope).view_as_step();
        let contexts = &self.shared.contexts;
        let github = frame.action.as_ref().map_or_else(
            || self.shared.github.clone(),
            |action| action.github_context(&self.shared.github),
        );
        let mut values = json!({
            "github": github,
            "runner": self.shared.runner,
            "env": contexts.env_value(&effects),
            "matrix": contexts.matrix,
            "needs": contexts.job.needs,
            "vars": contexts.job.vars,
            "steps": *SharedSetupState::lock_cell(&frame.steps),
        });
        (values.as_object_mut().zip(frame.inputs.clone()))
            .into_iter()
            .for_each(|(members, inputs)| {
                members.insert("inputs".to_owned(), inputs);
            });
        ExprContext {
            contexts: values,
            status,
            workspace: contexts.run.workspace.clone(),
            client: Arc::clone(&self.shared.expressions),
        }
    }
}
