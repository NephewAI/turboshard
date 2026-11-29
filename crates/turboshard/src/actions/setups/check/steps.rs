//! A setup's steps, and the actions they use.

use std::collections::BTreeSet;

use super::checker::Checker;
use super::place::Place;
use super::problem::Problem;
use super::scan::{Scan, Scope};
use crate::actions::setups::spec::{Setup, SetupBody, StepId, Target};
use crate::actions::setups::stepspec::{StepSpec, StepWork};
use crate::config::{ActionPath, ActionRef, ActionRefError, CommitSha};
use crate::environment::Reason;

impl Checker<'_> {
    /// Checks one setup, returning the ids its expressions read.
    pub(super) fn setup(&mut self, setup: &Setup) -> BTreeSet<StepId> {
        let at = Place::setup(setup.capability.clone());
        match &setup.body {
            SetupBody::Action(used) => {
                let mut scan = Scan::default();
                let with = used.with.values().map(AsRef::<str>::as_ref);
                let env = used.env.values().map(AsRef::<str>::as_ref);
                with.chain(env)
                    .for_each(|text| scan.text(text, Scope::Config));
                if let ActionRef::Local(path) = &used.uses {
                    self.local(&at, path);
                }
                scan.problems.into_iter().for_each(|p| self.report(&at, p));
                scan.reads
            }
            SetupBody::Steps(steps) => {
                let specs = steps.iter().map(StepSpec::from_job);
                self.steps(&at, specs, Scope::Config)
            }
        }
    }

    /// Checks steps in order, returning the ids their expressions read.
    pub(super) fn steps(
        &mut self,
        at: &Place,
        specs: impl Iterator<Item = Result<StepSpec, Reason>>,
        scope: Scope,
    ) -> BTreeSet<StepId> {
        let mut reads = BTreeSet::new();
        for (index, spec) in specs.enumerate() {
            let label = match &spec {
                Ok(spec) => spec.label(index),
                Err(_) => StepId::from(format!("#{}", index.saturating_add(1))),
            };
            let place = at.at(match &at.step {
                Some(parent) => StepId::from(format!("{parent} / {label}")),
                None => label,
            });
            match spec {
                Ok(spec) => reads.extend(self.step(&place, &spec, scope)),
                Err(reason) => {
                    self.report(&place, Problem::Unsupported { reason });
                }
            }
        }
        reads
    }

    /// Checks one step's texts and the action it uses.
    fn step(
        &mut self,
        at: &Place,
        spec: &StepSpec,
        scope: Scope,
    ) -> BTreeSet<StepId> {
        let mut scan = Scan::default();
        scan.step(spec, scope);
        scan.problems.into_iter().for_each(|p| self.report(at, p));
        if let StepWork::Uses { uses, .. } = &spec.work {
            self.uses(at, uses, scope);
        }
        scan.reads
    }

    /// Checks the action a `uses` names: it parses, and is pinned in config.
    fn uses(&mut self, at: &Place, uses: &StepId, scope: Scope) {
        match uses.as_ref().parse::<Target>() {
            Err(error) => self.report(at, Problem::Reference(error)),
            Ok(Target::Local(path)) => self.local(at, &path),
            Ok(Target::Remote { at: git_ref, .. }) => {
                let pinned = git_ref.0.parse::<CommitSha>().is_ok();
                if !pinned && scope == Scope::Config {
                    let given = ActionPath::from(uses.as_ref());
                    let pin = ActionPath::from(git_ref.0);
                    let error = ActionRefError::NotASha { given, pin };
                    self.report(at, Problem::Reference(error));
                }
            }
        }
    }
}
