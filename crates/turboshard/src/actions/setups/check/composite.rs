//! A composite action's steps, checked as the action's own.

use github_actions_models::action::Step;

use super::actions::Actions;
use super::findings::Findings;
use super::pinning::Pinning;
use super::place::Place;
use super::scan::{Scan, Scope};
use crate::actions::setups::spec::StepId;
use crate::actions::setups::stepspec::StepSpec;

/// A composite action's steps, at the action's place.
pub(super) struct CompositeSteps<'a> {
    /// The action's place.
    pub(super) at: &'a Place,
    /// Its steps.
    pub(super) steps: &'a [Step],
}

impl CompositeSteps<'_> {
    /// Reads each step's texts and checks the actions the steps use.
    pub(super) fn check(
        &self,
        actions: &mut Actions<'_>,
        scan: &mut Scan,
        findings: &mut Findings,
    ) {
        for (index, step) in self.steps.iter().enumerate() {
            let spec = StepSpec::from_action(step);
            scan.step(&spec, Scope::Composite);
            let label = format!(
                "{} / {}",
                self.at
                    .step
                    .as_ref()
                    .map(ToString::to_string)
                    .unwrap_or_default(),
                spec.label(index)
            );
            let place = self.at.at(StepId::from(label));
            actions.uses(&place, &spec, Pinning::Optional, findings);
        }
    }
}
