//! This module checks the steps of a setup and the actions that they use.

use std::collections::BTreeSet;
use turboshard_config::StepId;

use super::checker::{CheckedSetup, SetupChecker};
use super::place::CheckPlace;
use super::plan::SetupSteps;
use super::scan::{ScanScope, StepScan};
use crate::InvalidSetupError;
use crate::check::recipe::{ActionTarget, SetupRecipe};
use crate::runner::spec::{StepSpec, StepWork};

impl SetupChecker<'_> {
    /// Converts and checks one setup, reporting every step that does not
    /// convert.
    pub(super) fn check_setup(&mut self, setup: SetupRecipe) -> CheckedSetup {
        let at = CheckPlace::from(setup.capability.clone());
        let specs = setup.steps.iter().map(StepSpec::from_job);
        let (steps, mut reads) =
            self.check_steps(&at, specs, ScanScope::Config);
        let post_specs = setup.post.iter().map(StepSpec::from_job);
        let (post, post_reads) =
            self.check_steps(&at, post_specs, ScanScope::Config);
        reads.extend(post_reads);
        CheckedSetup {
            capability: setup.capability,
            after: setup.after,
            reads,
            steps: SetupSteps { steps, post },
        }
    }

    /// Checks steps in order and returns the ones that converted, with the step
    /// ids that their expressions read.
    pub(super) fn check_steps(
        &mut self,
        at: &CheckPlace,
        specs: impl Iterator<Item = Result<StepSpec, InvalidSetupError>>,
        scope: ScanScope,
    ) -> (Vec<StepSpec>, BTreeSet<StepId>) {
        let mut checked = Vec::new();
        let mut reads = BTreeSet::new();
        for (index, spec) in specs.enumerate() {
            let label = match &spec {
                Ok(spec) => spec.step_label(index),
                Err(_) => format!("#{}", index.saturating_add(1)),
            };
            let place = at.with_step(match &at.step {
                Some(parent) => format!("{parent} / {label}"),
                None => label,
            });
            match spec {
                Ok(spec) => {
                    reads.extend(self.check_step(&place, &spec, scope));
                    checked.push(spec);
                }
                Err(problem) => self.report_problem(&place, problem),
            }
        }
        (checked, reads)
    }

    /// Checks the texts of one step and the action that it uses.
    fn check_step(
        &mut self,
        at: &CheckPlace,
        spec: &StepSpec,
        scope: ScanScope,
    ) -> BTreeSet<StepId> {
        let mut scan = StepScan::default();
        scan.scan_step(spec, scope);
        scan.problems
            .into_iter()
            .for_each(|p| self.report_problem(at, p));
        if let StepWork::Uses {
            uses: ActionTarget::Local(path),
            ..
        } = &spec.work
        {
            self.check_local_action(at, path);
        }
        scan.reads
    }
}
