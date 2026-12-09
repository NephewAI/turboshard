//! This module checks the local actions that a setup uses.

use github_actions_models::action::Runs;
use github_actions_models::common::If;

use super::checker::SetupChecker;
use super::place::CheckPlace;
use super::scan::{ScanScope, StepScan};
use crate::InvalidSetupError;
use crate::runner::dir::ActionDir;
use crate::runner::node::NodeRuntime;
use crate::runner::spec::StepSpec;

impl SetupChecker<'_> {
    /// Checks a local action once, confirming that it exists, has a supported
    /// runtime and holds sound expressions.
    pub(super) fn check_local_action(&mut self, at: &CheckPlace, path: &str) {
        let dir = self.root.join(path);
        if !self.seen.insert(dir.clone()) {
            return;
        }
        let dir = match ActionDir::read_action_file(&dir) {
            Ok(dir) => dir,
            Err(error) => {
                return self.report_problem(at, error);
            }
        };
        let at = at.with_step(format!("$/{path}"));
        let mut scan = StepScan::default();
        self.check_runs(&at, &dir.action.runs, &mut scan);
        let outputs = dir.action.outputs.values();
        for output in outputs.filter_map(|o| o.value.as_deref()) {
            scan.scan_text(output, ScanScope::Composite);
        }
        scan.problems
            .into_iter()
            .for_each(|p| self.report_problem(&at, p));
    }

    /// Checks the kind of an action's `runs` section and the expressions inside
    /// it.
    fn check_runs(
        &mut self,
        at: &CheckPlace,
        runs: &Runs,
        scan: &mut StepScan,
    ) {
        match runs {
            Runs::Docker(_) => {
                let step = at.step.as_ref().map(ToString::to_string);
                let action = step.unwrap_or_default();
                self.report_problem(at, InvalidSetupError::Docker { action });
            }
            Runs::JavaScript(js) => {
                if let Err(error) = js.using.parse::<NodeRuntime>() {
                    self.report_problem(
                        at,
                        InvalidSetupError::Runtime { using: error.using },
                    );
                }
                let hooks = [&js.pre_if, &js.post_if].into_iter().flatten();
                for hook in hooks {
                    if let If::Expr(text) = hook {
                        scan.scan_condition(text, ScanScope::Composite);
                    }
                }
            }
            Runs::Composite(composite) => {
                let specs = composite.steps.iter().map(StepSpec::from_action);
                let (_, _) = self.check_steps(at, specs, ScanScope::Composite);
            }
        }
    }
}
