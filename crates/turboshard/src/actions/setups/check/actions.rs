//! The local actions a setup uses: they exist, run, and hold sound expressions.

use github_actions_models::action::Runs;
use github_actions_models::common::If;

use super::checker::Checker;
use super::place::Place;
use super::problem::Problem;
use super::scan::{Scan, Scope};
use crate::actions::setups::action::{ActionDir, ShownPath};
use crate::actions::setups::node::NodeRuntime;
use crate::actions::setups::spec::StepId;
use crate::actions::setups::stepspec::StepSpec;
use crate::config::RepoPath;

impl Checker<'_> {
    /// Checks a local action once: it exists, runs and has sound expressions.
    pub(super) fn local(&mut self, at: &Place, path: &RepoPath) {
        let dir = self.root.join(&path.0);
        if !self.seen.insert(dir.clone()) {
            return;
        }
        let dir = match ActionDir::read(&dir) {
            Ok(dir) => dir,
            Err(error) => return self.report(at, Problem::Action(error)),
        };
        let at = at.at(StepId::from(format!("$/{path}")));
        let mut scan = Scan::default();
        self.runs(&at, &dir.action.runs, &mut scan);
        let outputs = dir.action.outputs.values();
        for output in outputs.filter_map(|o| o.value.as_deref()) {
            scan.text(output, Scope::Composite);
        }
        scan.problems.into_iter().for_each(|p| self.report(&at, p));
    }

    /// Checks what an action runs: the kind, and the expressions in it.
    fn runs(&mut self, at: &Place, runs: &Runs, scan: &mut Scan) {
        match runs {
            Runs::Docker(_) => {
                let step = at.step.as_ref().map(ToString::to_string);
                let action = ShownPath::from(step.unwrap_or_default());
                self.report(at, Problem::Docker { action });
            }
            Runs::JavaScript(js) => {
                if let Err(error) = js.using.parse::<NodeRuntime>() {
                    self.report(at, Problem::Runtime { using: error.using });
                }
                let hooks = [&js.pre_if, &js.post_if].into_iter().flatten();
                for hook in hooks {
                    if let If::Expr(text) = hook {
                        scan.condition(text, Scope::Composite);
                    }
                }
            }
            Runs::Composite(composite) => {
                let specs = composite.steps.iter().map(StepSpec::from_action);
                self.steps(at, specs, Scope::Composite);
            }
        }
    }
}
