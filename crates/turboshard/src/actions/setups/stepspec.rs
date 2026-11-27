//! A step from the config or from a composite action, in one shape.

use github_actions_models::action::{
    Step as ActionStep, StepBody as ActionBody,
};
use github_actions_models::common::expr::LoE;
use github_actions_models::common::{Env, If, Uses};
use github_actions_models::workflow::job::{
    RunStep, SharedStepFields, Step as JobStep, UsesStep,
};
use turboshard_plan::EnvVar;

use super::expr::ExprText;
use super::spec::{ActionUse, StepId};
use crate::environment::{InputName, Reason};

/// Names with their texts, and why a map written as one expression isn't read.
type Pairs<K> = (Vec<(K, ExprText)>, Vec<Reason>);

/// A step's work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum StepWork {
    /// A script for a shell.
    Run {
        /// The script.
        script: ExprText,
        /// The shell, by name or as a command with `{0}`.
        shell: Option<ExprText>,
        /// Where it runs, relative to the workspace.
        directory: Option<ExprText>,
    },
    /// An action.
    Uses {
        /// Its `uses` text.
        uses: StepId,
        /// Its inputs.
        with: Vec<(InputName, ExprText)>,
    },
}

/// A step to run: from `steps:` in the config or from a composite action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct StepSpec {
    /// Its id, which `steps.<id>` reads.
    pub(crate) id: Option<StepId>,
    /// Its name, for the log.
    pub(crate) name: Option<ExprText>,
    /// Its `if`, bare or wrapped.
    pub(crate) condition: Option<ExprText>,
    /// Its env.
    pub(crate) env: Vec<(EnvVar, ExprText)>,
    /// Its `continue-on-error`.
    pub(crate) tolerate: Option<ExprText>,
    /// What it does.
    pub(crate) work: StepWork,
    /// Parts of it written as expressions where a map belongs.
    pub(crate) unsupported: Vec<Reason>,
}

impl StepSpec {
    /// The step from a config's `steps:`; none for steps only a workflow runs.
    pub(crate) fn from_job(step: &JobStep) -> Result<Self, Reason> {
        match step {
            JobStep::Run(run) => Ok(Self::from_run(run)),
            JobStep::Uses(uses) => Ok(Self::from_uses(uses)),
            _ => {
                Err(Reason::from("only `run` and `uses` steps run in a setup"))
            }
        }
    }

    /// A job step that runs a script.
    fn from_run(run: &RunStep) -> Self {
        let mut spec = Self::shared(&run.shared);
        spec.work = StepWork::Run {
            script: ExprText::from(run.run.as_str()),
            shell: run.shell.as_ref().map(Self::text_of),
            directory: run.working_directory.as_deref().map(ExprText::from),
        };
        spec
    }

    /// A job step that uses an action.
    fn from_uses(step: &UsesStep) -> Self {
        let mut spec = Self::shared(&step.shared);
        let (with, plain) = Self::pairs::<InputName>(&step.with);
        spec.unsupported.extend(plain);
        spec.work = StepWork::Uses {
            uses: StepId::from(Self::raw(&step.uses)),
            with: with
                .into_iter()
                .map(|(k, v)| (InputName::from(k.as_ref()), v))
                .collect(),
        };
        spec
    }

    /// The fields every job step has.
    fn shared(shared: &SharedStepFields) -> Self {
        let (env, unsupported) = Self::pairs(&shared.env);
        Self {
            id: shared.id.as_deref().map(StepId::from),
            name: shared.name.as_deref().map(ExprText::from),
            condition: shared.r#if.as_ref().map(Self::condition_of),
            env,
            tolerate: Self::tolerate_of(&shared.continue_on_error),
            work: StepWork::Run {
                script: ExprText::from(""),
                shell: None,
                directory: None,
            },
            unsupported,
        }
    }

    /// The step from a composite action's `steps:`.
    pub(crate) fn from_action(step: &ActionStep) -> Self {
        let (env, mut unsupported) = Self::pairs(&step.env);
        let work = Self::work_of(&step.body, &mut unsupported);
        Self {
            id: step.id.as_deref().map(StepId::from),
            name: step.name.as_deref().map(ExprText::from),
            condition: step.r#if.as_ref().map(Self::condition_of),
            env,
            tolerate: Self::tolerate_of(&step.continue_on_error),
            work,
            unsupported,
        }
    }

    /// What a composite step does; notes what it can't read in `unsupported`.
    fn work_of(body: &ActionBody, unsupported: &mut Vec<Reason>) -> StepWork {
        match body {
            ActionBody::Run {
                run,
                shell,
                working_directory,
            } => StepWork::Run {
                script: ExprText::from(run.as_str()),
                shell: Some(Self::text_of(shell)),
                directory: working_directory.as_deref().map(ExprText::from),
            },
            ActionBody::Uses { uses, with } => {
                let (with, plain) = Self::pairs::<InputName>(with);
                unsupported.extend(plain);
                StepWork::Uses {
                    uses: StepId::from(Self::raw(uses)),
                    with: with
                        .into_iter()
                        .map(|(k, v)| (InputName::from(k.as_ref()), v))
                        .collect(),
                }
            }
        }
    }

    /// The `uses` text as written.
    fn raw(uses: &Uses) -> String {
        match uses {
            Uses::Docker(image) => format!("docker://{}", image.raw()),
            other => other.raw().to_owned(),
        }
    }

    /// A literal-or-expression string as text.
    fn text_of(value: &LoE<String>) -> ExprText {
        match value {
            LoE::Expr(expr) => ExprText::from(expr.as_curly()),
            LoE::Literal(text) => ExprText::from(text.as_str()),
        }
    }

    /// A `continue-on-error` as text, none when it is a plain `false`.
    fn tolerate_of(value: &LoE<bool>) -> Option<ExprText> {
        match value {
            LoE::Expr(expr) => Some(ExprText::from(expr.as_curly())),
            LoE::Literal(true) => Some(ExprText::from("true")),
            LoE::Literal(false) => None,
        }
    }

    /// An `if` as text.
    fn condition_of(condition: &If) -> ExprText {
        match condition {
            If::Bool(flag) => ExprText::from(flag.to_string()),
            If::Expr(text) => ExprText::from(text.as_str()),
        }
    }

    /// A map of values, or why it isn't one.
    fn pairs<K: From<String>>(map: &LoE<Env>) -> Pairs<K> {
        match map {
            LoE::Literal(env) => (
                env.iter()
                    .map(|(k, v)| {
                        (K::from(k.clone()), ExprText::from(v.to_string()))
                    })
                    .collect(),
                Vec::new(),
            ),
            LoE::Expr(_) => (
                Vec::new(),
                vec![Reason::from("`env` and `with` can't be one expression")],
            ),
        }
    }

    /// What to call the step in messages: its id, its name, or its place.
    pub(crate) fn label(&self, index: usize) -> StepId {
        let named = self
            .id
            .clone()
            .or_else(|| self.name.as_ref().map(|n| StepId::from(n.as_ref())));
        named.unwrap_or_else(|| {
            StepId::from(format!("#{}", index.saturating_add(1)))
        })
    }

    /// Every text but the `if` that may hold expressions.
    pub(crate) fn texts(&self) -> Vec<&ExprText> {
        let own = self
            .name
            .iter()
            .chain(self.tolerate.iter())
            .chain(self.env.iter().map(|(_, text)| text));
        let work: Vec<&ExprText> = match &self.work {
            StepWork::Run {
                script,
                shell,
                directory,
            } => std::iter::once(script)
                .chain(shell)
                .chain(directory)
                .collect(),
            StepWork::Uses { with, .. } => {
                with.iter().map(|(_, text)| text).collect()
            }
        };
        own.chain(work).collect()
    }
}

/// Whether text is an expression as it stands, as an `if` is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Bareness {
    /// The whole text is an expression unless it holds `${{`.
    Bare,
    /// Only what lies inside `${{ }}` is.
    Wrapped,
}

impl StepSpec {
    /// The step that runs a setup's action, whose id is the capability's name.
    pub(crate) fn action(
        capability: &turboshard_plan::CapName,
        used: &ActionUse,
    ) -> Self {
        Self {
            id: Some(StepId::from(capability.to_string())),
            name: None,
            condition: None,
            env: used
                .env
                .iter()
                .map(|(k, v)| (k.clone(), ExprText::from(v.as_ref())))
                .collect(),
            tolerate: None,
            work: StepWork::Uses {
                uses: StepId::from(used.uses.to_string()),
                with: used
                    .with
                    .iter()
                    .map(|(k, v)| (k.clone(), ExprText::from(v.as_ref())))
                    .collect(),
            },
            unsupported: Vec::new(),
        }
    }
}
