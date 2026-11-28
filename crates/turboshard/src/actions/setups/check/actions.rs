//! The actions a setup uses: they exist, run, and hold sound expressions.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use github_actions_models::action::Runs;
use github_actions_models::common::If;

use super::composite::CompositeSteps;
use super::findings::Findings;
use super::pinning::Pinning;
use super::place::Place;
use super::problem::Problem;
use super::scan::{Scan, Scope};
use crate::actions::setups::action::{ActionDir, ShownPath};
use crate::actions::setups::node::NodeRuntime;
use crate::actions::setups::spec::{ActionRef, RepoPath, StepId, Target};
use crate::actions::setups::stepspec::{Bareness, StepSpec, StepWork};

/// The local actions under the repository's root, each checked once.
pub(super) struct Actions<'r> {
    /// The repository's root, where local actions live.
    root: &'r Path,
    /// Local actions already checked.
    seen: BTreeSet<PathBuf>,
}

impl<'r> Actions<'r> {
    /// Actions whose local ones live under `root`.
    pub(super) fn new(root: &'r Path) -> Self {
        Self {
            root,
            seen: BTreeSet::new(),
        }
    }

    /// Checks the action a step uses, if it uses one.
    pub(super) fn uses(
        &mut self,
        at: &Place,
        step: &StepSpec,
        pinning: Pinning,
        findings: &mut Findings,
    ) {
        let StepWork::Uses { uses, .. } = &step.work else {
            return;
        };
        match &uses.target {
            Err(error) => {
                findings.report(at, Problem::Reference(error.clone()));
            }
            Ok(Target::Local(path)) => self.local(at, path, findings),
            Ok(Target::Remote { at: git_ref, .. }) => {
                if let Some(error) = pinning.check(git_ref) {
                    findings.report(at, Problem::Reference(error));
                }
            }
        }
    }

    /// Checks a setup's action.
    pub(super) fn action_ref(
        &mut self,
        at: &Place,
        action: &ActionRef,
        findings: &mut Findings,
    ) {
        if let ActionRef::Local(path) = action {
            self.local(at, path, findings);
        }
    }

    /// Checks a local action: it exists, runs, and holds sound expressions.
    fn local(&mut self, at: &Place, path: &RepoPath, findings: &mut Findings) {
        let dir = self.root.join(path.path());
        if !self.seen.insert(dir.clone()) {
            return;
        }
        let dir = match ActionDir::read(&dir) {
            Ok(dir) => dir,
            Err(error) => {
                return findings.report(at, Problem::Action(error));
            }
        };
        let at = at.at(StepId::from(format!("$/{path}")));
        let mut scan = Scan::default();
        self.runs(&at, &dir.action.runs, &mut scan, findings);
        for output in dir
            .action
            .outputs
            .values()
            .filter_map(|o| o.value.as_deref())
        {
            scan.text(output, Bareness::Wrapped, Scope::Composite);
        }
        findings.report_all(&at, scan.problems);
    }

    /// Checks what an action runs: the kind, and the expressions in it.
    fn runs(
        &mut self,
        at: &Place,
        runs: &Runs,
        scan: &mut Scan,
        findings: &mut Findings,
    ) {
        match runs {
            Runs::Docker(_) => {
                let action = ShownPath::from(
                    at.step
                        .as_ref()
                        .map(ToString::to_string)
                        .unwrap_or_default(),
                );
                findings.report(at, Problem::Docker { action });
            }
            Runs::JavaScript(js) => {
                if let Err(error) = js.using.parse::<NodeRuntime>() {
                    let using = error.using;
                    findings.report(at, Problem::Runtime { using });
                }
                for condition in [&js.pre_if, &js.post_if].into_iter().flatten()
                {
                    if let If::Expr(text) = condition {
                        scan.text(text, Bareness::Bare, Scope::Composite);
                    }
                }
            }
            Runs::Composite(composite) => {
                let steps = &composite.steps;
                CompositeSteps { at, steps }.check(self, scan, findings);
            }
        }
    }
}
