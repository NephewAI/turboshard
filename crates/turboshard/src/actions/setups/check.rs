//! The checks a plan makes before any shard runs, so a broken setup fails the plan.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use github_actions_expressions::Expr;
use github_actions_models::action::Runs;
use github_actions_models::common::If;
use turboshard_plan::CapName;

use super::action::{ActionDir, ActionError, ShownPath};
use super::expr::{ContextName, ExprError, ExprText, Piece};
use super::order::{Cycle, Waits};
use super::spec::{
    ActionRef, ActionRefError, CommitSha, RepoPath, Setup, SetupBody, StepId,
    Target,
};
use super::stepspec::{Bareness, StepSpec, StepWork};
use crate::environment::Reason;

text_type!(
    /// What to change to fix a problem, in a sentence.
    Suggestion
);

/// What is wrong with a setup.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Problem {
    /// A `${{ }}` that doesn't parse, or isn't closed.
    #[error(transparent)]
    Expression(ExprError),
    /// A context `run` can't supply to a setup.
    #[error("reads `{context}`, which turboshard can't see")]
    Unavailable {
        /// The context.
        context: ContextName,
    },
    /// `inputs`, outside a composite action.
    #[error("reads `inputs`, which only a composite action's steps have")]
    InputsOutsideAction,
    /// Two setups' steps share an id.
    #[error("step id `{id}` is also a step of `{first}`")]
    DuplicateId {
        /// The id.
        id: StepId,
        /// The capability whose step has it first.
        first: CapName,
    },
    /// Two setups for one capability.
    #[error("the capability has two setups")]
    DuplicateCapability,
    /// A local action whose metadata is missing or unreadable.
    #[error(transparent)]
    Action(ActionError),
    /// A Docker action.
    #[error("`{action}` is a Docker action, which `run` can't run")]
    Docker {
        /// Where the action is, or its image.
        action: ShownPath,
    },
    /// An action that is neither composite nor JavaScript.
    #[error(
        "the action runs `{using}`, but only composite and node actions run"
    )]
    Runtime {
        /// What its `using` says.
        using: Reason,
    },
    /// A `uses` that isn't one `run` can run from here.
    #[error(transparent)]
    Reference(ActionRefError),
    /// A step only a workflow can run, or written as an expression.
    #[error("{reason}")]
    Unsupported {
        /// Why.
        reason: Reason,
    },
    /// A read of `steps.<id>` that no setup's step has.
    #[error("reads `steps.{id}`, but no setup has a step `{id}`")]
    UnknownStep {
        /// The id.
        id: StepId,
    },
    /// An `after` naming a capability that has no setup.
    #[error("`after` names `{name}`, which has no setup")]
    UnknownAfter {
        /// The capability.
        name: CapName,
    },
    /// Setups waiting on each other in a circle.
    #[error("setups wait on each other: {}", Cycle(path.clone()))]
    Cycle {
        /// The setups, each waiting on the next.
        path: Vec<CapName>,
    },
}

/// A problem in one setup, at one step when it has one.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("setup `{capability}`{}: {problem}", Self::at(step.as_ref()))]
pub struct CheckError {
    /// The capability whose setup it is.
    pub capability: CapName,
    /// The step, or the action and step.
    pub step: Option<StepId>,
    /// What is wrong.
    pub problem: Problem,
}

/// Every problem the checks found.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub struct CheckErrors(pub Vec<CheckError>);

/// Which `${{ }}` contexts are in scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Scope {
    /// The config's own steps: no `inputs`.
    Config,
    /// A composite action's steps.
    Composite,
}

/// The setups, checked, with the order they wait in.
#[derive(Debug)]
pub struct SetupPlan {
    /// The setups by capability.
    setups: BTreeMap<CapName, Arc<Setup>>,
    /// Each setup's waits.
    waits: Waits,
    /// The order to merge exports in.
    order: Vec<CapName>,
}

/// Where in a setup a check is looking.
#[derive(Clone)]
struct Place {
    /// The capability.
    capability: CapName,
    /// The step, when inside one.
    step: Option<StepId>,
}

/// A setup's steps, converted for checking.
struct Prepared<'s> {
    /// The setup.
    setup: &'s Setup,
    /// Each of its steps, or why one can't run.
    steps: Vec<Result<StepSpec, Reason>>,
}

/// What a setup's texts hold.
#[derive(Default)]
struct Scan {
    /// What is wrong.
    problems: Vec<Problem>,
    /// The ids `steps.<id>` reads.
    reads: BTreeSet<StepId>,
}

/// The checks over every setup.
struct Checker<'r> {
    /// The repository's root, where local actions live.
    root: &'r Path,
    /// What has been found.
    errors: Vec<CheckError>,
    /// Which capability's step owns each id.
    owners: BTreeMap<StepId, CapName>,
    /// Local actions already checked.
    seen: BTreeSet<PathBuf>,
    /// The capabilities that have setups.
    capabilities: BTreeSet<CapName>,
}

impl fmt::Display for CheckErrors {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (n, error) in self.0.iter().enumerate() {
            if n > 0 {
                writeln!(out)?;
            }
            write!(out, "{error}")?;
        }
        Ok(())
    }
}

impl CheckError {
    /// The step as a message names it, with its leading comma.
    fn at(step: Option<&StepId>) -> String {
        step.map_or_else(String::new, |step| format!(", step `{step}`"))
    }

    /// What to change, when there is one thing to say.
    #[must_use]
    pub fn suggestion(&self) -> Option<Suggestion> {
        let text = match &self.problem {
            Problem::Unavailable { context } => format!(
                "{context} reach an action only through env: set NAME in the run step's env, then read ${{{{ env.NAME }}}}"
            ),
            Problem::Reference(
                ActionRefError::NotPinned { .. } | ActionRefError::NoRef { .. },
            ) => "pin the action to a full 40-digit commit SHA".to_owned(),
            Problem::Docker { .. } => {
                "use a composite or node action instead".to_owned()
            }
            Problem::Cycle { .. } => {
                "remove an `after` or a read of another setup's step output"
                    .to_owned()
            }
            _ => return None,
        };
        Some(Suggestion::from(text))
    }
}

impl Scan {
    /// Reads every expression in `text` for problems and `steps.<id>` reads.
    fn text(&mut self, text: &str, bareness: Bareness, scope: Scope) {
        let whole = matches!(bareness, Bareness::Bare) && !text.contains("${{");
        let pieces = if whole {
            Ok(vec![Piece::Expression(text)])
        } else {
            Piece::split(text)
        };
        match pieces {
            Err(error) => self.problems.push(Problem::Expression(error)),
            Ok(pieces) => {
                for piece in pieces {
                    if let Piece::Expression(body) = piece {
                        self.body(body, scope);
                    }
                }
            }
        }
    }

    /// Parses one expression and checks the contexts it reads.
    fn body(&mut self, body: &str, scope: Scope) {
        let parsed = match Expr::parse(body) {
            Ok(parsed) => parsed,
            Err(error) => {
                self.problems.push(Problem::Expression(ExprError::Parse {
                    text: ExprText::from(body),
                    reason: Reason::from(error.to_string()),
                }));
                return;
            }
        };
        for (context, _) in parsed.contexts() {
            self.read(&context.as_pattern().unwrap_or_default(), scope);
        }
    }

    /// Checks one context read, written as `name.part.part`.
    fn read(&mut self, pattern: &str, scope: Scope) {
        let mut parts = pattern.split('.');
        let name: ContextName = parts
            .next()
            .and_then(|n| n.parse().ok())
            .unwrap_or(ContextName::Other);
        match name {
            ContextName::Steps if scope == Scope::Config => {
                if let Some(id) = parts.next().filter(|id| !id.contains('*')) {
                    self.reads.insert(StepId::from(id));
                }
            }
            ContextName::Inputs if scope == Scope::Config => {
                self.problems.push(Problem::InputsOutsideAction);
            }
            ContextName::Secrets
            | ContextName::Vars
            | ContextName::Needs
            | ContextName::Strategy => {
                self.problems.push(Problem::Unavailable { context: name });
            }
            _ => {}
        }
    }

    /// Reads a step's texts.
    fn step(&mut self, step: &StepSpec, scope: Scope) {
        for text in step.texts() {
            self.text(text.as_ref(), Bareness::Wrapped, scope);
        }
        if let Some(condition) = &step.condition {
            self.text(condition.as_ref(), Bareness::Bare, scope);
        }
        self.problems.extend(step.unsupported.iter().map(|reason| {
            Problem::Unsupported {
                reason: reason.clone(),
            }
        }));
    }
}

impl<'s> Prepared<'s> {
    /// A setup's steps as specs; an action is no steps.
    fn of(setup: &'s Setup) -> Self {
        let steps = match &setup.body {
            SetupBody::Action(_) => Vec::new(),
            SetupBody::Steps(steps) => {
                steps.iter().map(StepSpec::from_job).collect()
            }
        };
        Self { setup, steps }
    }

    /// The ids its steps own: the capability's name for an action.
    fn ids(&self) -> Vec<StepId> {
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

impl<'r> Checker<'r> {
    /// A checker for setups whose local actions live under `root`.
    fn new(root: &'r Path) -> Self {
        Self {
            root,
            errors: Vec::new(),
            owners: BTreeMap::new(),
            seen: BTreeSet::new(),
            capabilities: BTreeSet::new(),
        }
    }

    /// Records a problem at a place.
    fn report(&mut self, at: &Place, problem: Problem) {
        self.errors.push(CheckError {
            capability: at.capability.clone(),
            step: at.step.clone(),
            problem,
        });
    }

    /// Records every problem of a scan at a place.
    fn report_all(&mut self, at: &Place, problems: Vec<Problem>) {
        for problem in problems {
            self.report(at, problem);
        }
    }

    /// Fills `owners`, reporting an id two setups share.
    fn own(&mut self, prepared: &[Prepared<'_>]) {
        for each in prepared {
            let capability = &each.setup.capability;
            let at = Place {
                capability: capability.clone(),
                step: None,
            };
            if !self.capabilities.insert(capability.clone()) {
                self.report(&at, Problem::DuplicateCapability);
            }
            for id in each.ids() {
                match self.owners.get(&id) {
                    Some(first) => {
                        let problem = Problem::DuplicateId {
                            id: id.clone(),
                            first: first.clone(),
                        };
                        self.report(
                            &Place {
                                step: Some(id),
                                ..at.clone()
                            },
                            problem,
                        );
                    }
                    None => {
                        self.owners.insert(id, capability.clone());
                    }
                }
            }
        }
    }

    /// Checks one setup, returning the ids its expressions read.
    fn setup(&mut self, prepared: &Prepared<'_>) -> BTreeSet<StepId> {
        let at = Place {
            capability: prepared.setup.capability.clone(),
            step: None,
        };
        let mut scan = Scan::default();
        match &prepared.setup.body {
            SetupBody::Action(used) => {
                for text in used.with.values().map(AsRef::<str>::as_ref) {
                    scan.text(text, Bareness::Wrapped, Scope::Config);
                }
                for text in used.env.values().map(AsRef::<str>::as_ref) {
                    scan.text(text, Bareness::Wrapped, Scope::Config);
                }
                self.action_ref(&at, &used.uses);
            }
            SetupBody::Steps(_) => self.steps(&at, prepared, &mut scan),
        }
        self.report_all(&at, scan.problems);
        scan.reads
    }

    /// Checks the steps of a config setup.
    fn steps(&mut self, at: &Place, prepared: &Prepared<'_>, scan: &mut Scan) {
        for (index, step) in prepared.steps.iter().enumerate() {
            match step {
                Err(reason) => {
                    let label =
                        StepId::from(format!("#{}", index.saturating_add(1)));
                    let at = Place {
                        step: Some(label),
                        ..at.clone()
                    };
                    self.report(
                        &at,
                        Problem::Unsupported {
                            reason: reason.clone(),
                        },
                    );
                }
                Ok(step) => {
                    let at = Place {
                        step: Some(step.label(index)),
                        ..at.clone()
                    };
                    let mut own = Scan::default();
                    own.step(step, Scope::Config);
                    scan.reads.extend(own.reads);
                    self.report_all(&at, own.problems);
                    self.uses(&at, step, Pinning::Required);
                }
            }
        }
    }

    /// Checks the action a step uses, if it uses one.
    fn uses(&mut self, at: &Place, step: &StepSpec, pinning: Pinning) {
        let StepWork::Uses { uses, .. } = &step.work else {
            return;
        };
        match uses.as_ref().parse::<Target>() {
            Err(error) => self.report(at, Problem::Reference(error)),
            Ok(Target::Local(path)) => self.local(at, &path),
            Ok(Target::Remote { at: git_ref, .. }) => {
                if matches!(pinning, Pinning::Required)
                    && let Err(error) = git_ref.0.parse::<CommitSha>()
                {
                    self.report(at, Problem::Reference(error));
                }
            }
        }
    }

    /// Checks a setup's action.
    fn action_ref(&mut self, at: &Place, action: &ActionRef) {
        if let ActionRef::Local(path) = action {
            self.local(at, path);
        }
    }

    /// Checks a local action: it exists, runs, and holds sound expressions.
    fn local(&mut self, at: &Place, path: &RepoPath) {
        let dir = self.root.join(path.path());
        if !self.seen.insert(dir.clone()) {
            return;
        }
        let dir = match ActionDir::read(&dir) {
            Ok(dir) => dir,
            Err(error) => return self.report(at, Problem::Action(error)),
        };
        let at = Place {
            step: Some(StepId::from(format!("$/{path}"))),
            ..at.clone()
        };
        let mut scan = Scan::default();
        self.runs(&at, &dir.action.runs, &mut scan);
        for output in dir
            .action
            .outputs
            .values()
            .filter_map(|o| o.value.as_deref())
        {
            scan.text(output, Bareness::Wrapped, Scope::Composite);
        }
        self.report_all(&at, scan.problems);
    }

    /// Checks what an action runs: the kind, and the expressions in it.
    fn runs(&mut self, at: &Place, runs: &Runs, scan: &mut Scan) {
        match runs {
            Runs::Docker(_) => {
                let action = ShownPath::from(
                    at.step
                        .as_ref()
                        .map(ToString::to_string)
                        .unwrap_or_default(),
                );
                self.report(at, Problem::Docker { action });
            }
            Runs::JavaScript(js) => {
                if !js.using.starts_with("node") {
                    let using = Reason::from(js.using.as_str());
                    self.report(at, Problem::Runtime { using });
                }
                for condition in [&js.pre_if, &js.post_if].into_iter().flatten()
                {
                    if let If::Expr(text) = condition {
                        scan.text(text, Bareness::Bare, Scope::Composite);
                    }
                }
            }
            Runs::Composite(composite) => {
                self.composite(at, &composite.steps, scan);
            }
        }
    }

    /// Checks a composite action's steps.
    fn composite(
        &mut self,
        at: &Place,
        steps: &[github_actions_models::action::Step],
        scan: &mut Scan,
    ) {
        for (index, step) in steps.iter().enumerate() {
            let spec = StepSpec::from_action(step);
            scan.step(&spec, Scope::Composite);
            let label = format!(
                "{} / {}",
                at.step
                    .as_ref()
                    .map(ToString::to_string)
                    .unwrap_or_default(),
                spec.label(index)
            );
            let place = Place {
                step: Some(StepId::from(label)),
                ..at.clone()
            };
            self.uses(&place, &spec, Pinning::Optional);
        }
    }
}

/// Whether a remote action must be pinned to a commit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pinning {
    /// In the config, where nothing else reads the pin.
    Required,
    /// Inside an action's own files, where tools read the ref.
    Optional,
}

impl SetupPlan {
    /// Checks every setup against the repository at `root`; no shard has run.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard::actions::setups::SetupPlan;
    ///
    /// let plan = SetupPlan::check(Vec::new(), std::path::Path::new("."));
    /// assert!(plan.is_ok());
    /// ```
    pub fn check(setups: Vec<Setup>, root: &Path) -> Result<Self, CheckErrors> {
        let prepared: Vec<Prepared<'_>> =
            setups.iter().map(Prepared::of).collect();
        let mut checker = Checker::new(root);
        checker.own(&prepared);
        let mut waits = Waits::new();
        for each in &prepared {
            let reads = checker.setup(each);
            let own = &each.setup.capability;
            waits.insert(own.clone(), checker.waits_of(each, &reads));
        }
        let order = checker.finish(&waits)?;
        let setups = setups
            .into_iter()
            .map(|setup| (setup.capability.clone(), Arc::new(setup)))
            .collect();
        Ok(Self {
            setups,
            waits,
            order,
        })
    }

    /// The setup for a capability, if it has one.
    #[must_use]
    pub fn setup(&self, capability: &CapName) -> Option<&Arc<Setup>> {
        self.setups.get(capability)
    }

    /// The capabilities that have setups, in the order exports merge.
    #[must_use]
    pub fn order(&self) -> &[CapName] {
        &self.order
    }

    /// The setups a capability's setup waits for.
    #[must_use]
    pub fn waits_for(&self, capability: &CapName) -> BTreeSet<CapName> {
        self.waits.get(capability).cloned().unwrap_or_default()
    }

    /// The capabilities among `needs` that have setups, and everything they wait for.
    #[must_use]
    pub fn closure(&self, needs: &BTreeSet<CapName>) -> BTreeSet<CapName> {
        let mut all = BTreeSet::new();
        let mut todo: Vec<CapName> = needs
            .iter()
            .filter(|cap| self.setups.contains_key(*cap))
            .cloned()
            .collect();
        while let Some(next) = todo.pop() {
            if all.insert(next.clone()) {
                todo.extend(self.waits_for(&next));
            }
        }
        all
    }
}

impl Checker<'_> {
    /// What a setup waits for: its `after` and the owners of the steps it reads.
    fn waits_of(
        &mut self,
        each: &Prepared<'_>,
        reads: &BTreeSet<StepId>,
    ) -> BTreeSet<CapName> {
        let own = &each.setup.capability;
        let at = Place {
            capability: own.clone(),
            step: None,
        };
        let mut waits = BTreeSet::new();
        for name in &each.setup.after {
            if self.capabilities.contains(name) {
                waits.insert(name.clone());
            } else {
                self.report(&at, Problem::UnknownAfter { name: name.clone() });
            }
        }
        for id in reads {
            match self.owners.get(id) {
                Some(owner) if owner != own => {
                    waits.insert(owner.clone());
                }
                Some(_) => {}
                None => {
                    self.report(&at, Problem::UnknownStep { id: id.clone() });
                }
            }
        }
        waits
    }

    /// The order, or the errors found, cycles included.
    fn finish(mut self, waits: &Waits) -> Result<Vec<CapName>, CheckErrors> {
        let order = Cycle::order(waits);
        if let Err(cycle) = &order
            && let Some(first) = cycle.0.first()
        {
            let at = Place {
                capability: first.clone(),
                step: None,
            };
            self.report(
                &at,
                Problem::Cycle {
                    path: cycle.0.clone(),
                },
            );
        }
        match order {
            Ok(order) if self.errors.is_empty() => Ok(order),
            _ => Err(CheckErrors(self.errors)),
        }
    }
}

impl SetupPlan {
    /// Every setup `capability` waits for, directly or not, in merge order.
    #[must_use]
    pub fn inherits(&self, capability: &CapName) -> Vec<CapName> {
        let mut seen = BTreeSet::new();
        let mut todo: Vec<CapName> =
            self.waits_for(capability).into_iter().collect();
        while let Some(next) = todo.pop() {
            if seen.insert(next.clone()) {
                todo.extend(self.waits_for(&next));
            }
        }
        self.order
            .iter()
            .filter(|cap| seen.contains(*cap))
            .cloned()
            .collect()
    }
}
