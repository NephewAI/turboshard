//! A setup's steps, and the actions they use.

use std::collections::BTreeSet;
use turboshard_config::StepId;

use super::check_place::CheckPlace;
use super::invalid_setup_error::InvalidSetupError;
use super::setup_checker::SetupChecker;
use super::step_scan::{ScanScope, StepScan};
use crate::setup_recipe::{ActionTarget, SetupBody, SetupRecipe};
use crate::step_spec::{StepSpec, StepWork};
use gix_hash::ObjectId;
use turboshard_config::{ActionRef, ActionRefError};

impl SetupChecker<'_> {
    /// Checks one setup, returning the ids its expressions read.
    pub(super) fn check_setup(
        &mut self,
        setup: &SetupRecipe,
    ) -> BTreeSet<StepId> {
        let at = CheckPlace::from(setup.capability.clone());
        match &setup.body {
            SetupBody::Action(used) => {
                let mut scan = StepScan::default();
                let with = used.with.values().map(AsRef::<str>::as_ref);
                let env = used.env.values().map(AsRef::<str>::as_ref);
                with.chain(env)
                    .for_each(|text| scan.scan_text(text, ScanScope::Config));
                if let ActionRef::Local(path) = &used.uses {
                    self.check_local_action(&at, path);
                }
                scan.problems
                    .into_iter()
                    .for_each(|p| self.report_problem(&at, p));
                scan.reads
            }
            SetupBody::Steps { steps, post } => {
                let specs = steps.iter().map(StepSpec::from_job);
                let mut reads = self.check_steps(&at, specs, ScanScope::Config);
                let post_specs = post.iter().map(StepSpec::from_job);
                reads.extend(self.check_steps(
                    &at,
                    post_specs,
                    ScanScope::Config,
                ));
                reads
            }
        }
    }

    /// Checks steps in order, returning the ids their expressions read.
    pub(super) fn check_steps(
        &mut self,
        at: &CheckPlace,
        specs: impl Iterator<Item = Result<StepSpec, String>>,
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
                Err(reason) => {
                    self.report_problem(
                        &place,
                        InvalidSetupError::Unsupported { reason },
                    );
                }
            }
        }
        reads
    }

    /// Checks one step's texts and the action it uses.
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

    /// Checks the action a `uses` names: it parses, and is pinned in config.
    fn check_uses(&mut self, at: &CheckPlace, uses: &str, scope: ScanScope) {
        match uses.parse::<ActionTarget>() {
            Err(error) => {
                self.report_problem(at, InvalidSetupError::Reference(error));
            }
            Ok(ActionTarget::Local(path)) => self.check_local_action(at, &path),
            Ok(ActionTarget::Remote { at: git_ref, .. }) => {
                let pinned = git_ref.parse::<ObjectId>().is_ok();
                if !pinned && scope == ScanScope::Config {
                    let given = uses.to_owned();
                    let pin = git_ref;
                    let error = ActionRefError::NotASha { given, pin };
                    self.report_problem(
                        at,
                        InvalidSetupError::Reference(error),
                    );
                }
            }
        }
    }
}
