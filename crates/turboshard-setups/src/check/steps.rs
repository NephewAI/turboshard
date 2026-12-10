//! This module checks the steps of a setup.

use std::collections::BTreeSet;
use turboshard_config::StepId;

use super::checker::{CheckedSetup, SetupChecker};
use super::place::CheckPlace;
use super::plan::SetupSteps;
use super::scan::StepScan;
use crate::InvalidSetupError;
use crate::check::recipe::SetupRecipe;
use crate::runner::spec::StepSpec;

/// The steps of a list that converted, with the step ids that their
/// expressions read.
struct CheckedSteps {
    /// The steps that converted, in order.
    specs: Vec<StepSpec>,
    /// The ids that `steps.<id>` expressions read.
    reads: BTreeSet<StepId>,
}

impl SetupChecker {
    /// Converts and checks one setup, reporting every step that does not
    /// convert.
    pub(super) fn check_setup(&mut self, setup: SetupRecipe) -> CheckedSetup {
        let at = CheckPlace::from(setup.capability.clone());
        let expand = |offset: usize| {
            move |(n, step): (usize, &_)| {
                StepSpec::expand_job(step, offset.saturating_add(n))
            }
        };
        let specs = setup.steps.iter().enumerate().flat_map(expand(0));
        let steps = self.check_steps(&at, specs);
        let after_steps = expand(setup.steps.len());
        let post_specs = setup.post.iter().enumerate().flat_map(after_steps);
        let post = self.check_steps(&at, post_specs);
        CheckedSetup {
            capability: setup.capability,
            after: setup.after,
            reads: steps.reads.into_iter().chain(post.reads).collect(),
            steps: SetupSteps {
                steps: steps.specs,
                post: post.specs,
            },
        }
    }

    /// Checks steps in order, reporting the ones that do not convert.
    fn check_steps(
        &mut self,
        at: &CheckPlace,
        specs: impl Iterator<Item = Result<StepSpec, InvalidSetupError>>,
    ) -> CheckedSteps {
        let mut checked = CheckedSteps {
            specs: Vec::new(),
            reads: BTreeSet::new(),
        };
        for (index, spec) in specs.enumerate() {
            match spec {
                Ok(spec) => {
                    let place = at.with_step(spec.step_label(index));
                    checked.reads.extend(self.check_step(&place, &spec));
                    checked.specs.push(spec);
                }
                Err(problem) => {
                    let label = format!("#{}", index.saturating_add(1));
                    self.report_problem(&at.with_step(label), problem);
                }
            }
        }
        checked
    }

    /// Checks the texts of one step.
    fn check_step(
        &mut self,
        at: &CheckPlace,
        spec: &StepSpec,
    ) -> BTreeSet<StepId> {
        let mut scan = StepScan::default();
        scan.scan_step(spec);
        scan.problems
            .into_iter()
            .for_each(|p| self.report_problem(at, p));
        scan.reads
    }
}
