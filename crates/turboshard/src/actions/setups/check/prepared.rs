//! A setup's steps, converted for checking.

use super::place::Place;
use crate::actions::setups::spec::{Setup, SetupBody, StepId};
use crate::actions::setups::stepspec::StepSpec;
use crate::environment::Reason;

/// A setup's steps, converted for checking.
pub(super) struct Prepared<'s> {
    /// The setup.
    pub(super) setup: &'s Setup,
    /// Each of its steps, or why one can't run.
    pub(super) steps: Vec<Result<StepSpec, Reason>>,
}

impl<'s> Prepared<'s> {
    /// A setup's steps as specs; an action is no steps.
    pub(super) fn of(setup: &'s Setup) -> Self {
        let steps = match &setup.body {
            SetupBody::Action(_) => Vec::new(),
            SetupBody::Steps(steps) => {
                steps.iter().map(StepSpec::from_job).collect()
            }
        };
        Self { setup, steps }
    }

    /// The setup as a place, at no step.
    pub(super) fn place(&self) -> Place {
        Place::setup(self.setup.capability.clone())
    }

    /// The ids its steps own: the capability's name for an action.
    pub(super) fn ids(&self) -> Vec<StepId> {
        match &self.setup.body {
            SetupBody::Action(_) => {
                vec![StepId::from(self.setup.capability.to_string())]
            }
            SetupBody::Steps(_) => self
                .steps
                .iter()
                .flatten()
                .filter_map(|step| step.id.clone())
                .collect(),
        }
    }
}
