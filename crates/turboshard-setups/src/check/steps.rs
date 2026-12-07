//! This module checks the steps of a setup and the actions that they use.

use std::collections::BTreeSet;
use turboshard_config::StepId;

use super::checker::SetupChecker;
use super::place::CheckPlace;
use super::scan::{ScanScope, StepScan};
use crate::InvalidSetupError;
use crate::check::recipe::{ActionTarget, SetupRecipe};
use crate::runner::spec::{StepSpec, StepWork};
use turboshard_config::ActionRef;

impl SetupChecker<'_> {
    /// Checks one setup and returns the step ids that its expressions read.
    pub(super) fn check_setup(
        &mut self,
        setup: &SetupRecipe,
    ) -> BTreeSet<StepId> {
        let at = CheckPlace::from(setup.capability.clone());
        let specs = setup.steps.iter().map(StepSpec::from_job);
        let mut reads = self.check_steps(&at, specs, ScanScope::Config);
        let post_specs = setup.post.iter().map(StepSpec::from_job);
        reads.extend(self.check_steps(&at, post_specs, ScanScope::Config));
        reads
    }

    /// Checks steps in order and returns the step ids that their expressions
    /// read.
    pub(super) fn check_steps(
        &mut self,
        at: &CheckPlace,
        specs: impl Iterator<Item = Result<StepSpec, InvalidSetupError>>,
        scope: ScanScope,
    ) -> BTreeSet<StepId> {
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
                Ok(spec) => reads.extend(self.check_step(&place, &spec, scope)),
                Err(problem) => self.report_problem(&place, problem),
            }
        }
        reads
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
        if let StepWork::Uses { uses, .. } = &spec.work {
            self.check_uses(at, uses, scope);
        }
        scan.reads
    }

    /// Checks a `uses` target: a local action must exist and a remote action in
    /// the config must be pinned.
    fn check_uses(
        &mut self,
        at: &CheckPlace,
        target: &ActionTarget,
        scope: ScanScope,
    ) {
        match target {
            ActionTarget::Local(path) => self.check_local_action(at, path),
            ActionTarget::Remote { .. } if scope == ScanScope::Config => {
                if let Err(error) = target.to_string().parse::<ActionRef>() {
                    self.report_problem(
                        at,
                        InvalidSetupError::Reference(error),
                    );
                }
            }
            ActionTarget::Remote { .. } => {}
        }
    }
}
