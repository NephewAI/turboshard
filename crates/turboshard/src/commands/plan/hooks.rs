//! The plan hooks: workflow steps that `plan` runs beside its own work, and
//! what their outputs decide.

mod answer;
mod decisions;
mod error;
mod hooked;
mod offered_tasks;
mod plan_stop;
mod settle;
mod trace_hooks;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use eyre::{WrapErr as _, ensure};
use futures::future::{BoxFuture, Shared};
use secrecy::SecretString;
use serde_json::Value;
use turboshard_config::{HookMoment, HookOutput, PlanHook};
use turboshard_plan::{CapName, EnvVar};
use turboshard_setups::protocol::EntryName;
use turboshard_setups::{
    ConditionStatus, PostResult, RunningSetups, SetupPlan,
};

pub(super) use self::answer::HookAnswer;
use self::error::HookError;
pub(super) use self::hooked::Hooked;
use self::hooked::PendingAnswer;
pub(super) use self::offered_tasks::OfferedTask;
use self::trace_hooks::TraceHooks;
use crate::commands::{CheckoutWorkspace, PlanInputs};
use crate::environment::ProcessEnvironment;

/// The answer of every hook, which every clone of the future shares.
type SharedAnswer =
    Shared<BoxFuture<'static, Result<Arc<HookAnswer>, Arc<HookError>>>>;

/// # Plan Hooks
///
/// The hooks of a plan while they run. Most start with the plan and run at the
/// same time as the hashing and the GitHub reads; the plan waits for them only
/// where it needs an answer. The others are held back until the traces are
/// judged.
pub(super) struct PlanHooks {
    /// The running hooks, as the setups engine runs them.
    running: RunningSetups,
    /// What the hooks that start with the plan decided, once all of them have
    /// finished.
    answer: PendingAnswer,
    /// The hooks held back until the traces are judged.
    traces: TraceHooks,
}

impl PlanHooks {
    /// Starts the hooks of the plan, holding back those that wait for the
    /// traces. The hooks read the `needs` and `vars` contexts from the inputs,
    /// and their own `defer-to` must agree with the `defer-to` input.
    pub(super) fn start(
        plan: &SetupPlan,
        hooks: &BTreeMap<CapName, PlanHook>,
        environment: &ProcessEnvironment,
        inputs: &PlanInputs,
        workspace: &CheckoutWorkspace,
    ) -> eyre::Result<Self> {
        let traces = TraceHooks::list_held(hooks, &workspace.temp);
        let names = Self::list_starting(plan, hooks)?;
        let list = traces.list.display().to_string();
        let bare = environment
            .build_plain_contexts(Value::Null)
            .wrap_err("couldn't make the plan hooks' contexts")?
            .with_job_contexts(inputs.read_job_contexts())
            .with_variable(EnvVar::from(TraceHooks::LIST_VARIABLE), list);
        let contexts = environment.attach_github(bare.clone());
        let contexts = contexts.unwrap_or_else(|error| {
            tracing::warn!("no token or action downloads for hooks: {error}");
            bare
        });
        let running = RunningSetups::start_needed(
            plan,
            &hooks.keys().cloned().collect(),
            &BTreeSet::new(),
            &traces.build_holds(),
            contexts,
        );
        let answer =
            Self::settle_answer(running.clone(), names, inputs.defer_to);
        Ok(Self {
            running,
            answer: PendingAnswer::from_future(answer),
            traces,
        })
    }

    /// Lists the hooks that start with the plan, and fails when one of them
    /// waits for a hook that is held back, since the plan judges no traces
    /// before the first ones answer.
    fn list_starting(
        plan: &SetupPlan,
        hooks: &BTreeMap<CapName, PlanHook>,
    ) -> eyre::Result<BTreeSet<CapName>> {
        let starts = |name: &CapName| {
            hooks
                .get(name)
                .is_some_and(|hook| hook.when == HookMoment::PlanStarts)
        };
        let names: BTreeSet<CapName> =
            hooks.keys().filter(|name| starts(name)).cloned().collect();
        let needed = plan.resolve_needed_setups(&names, &BTreeSet::new());
        let held = needed.iter().find(|name| !starts(name));
        ensure!(
            held.is_none(),
            "a plan hook that starts with the plan reads a step of `{}`, which \
             starts only once the traces are judged",
            held.map_or("", |name| &name.0)
        );
        Ok(names)
    }

    /// Waits for every hook and gives what they decided.
    pub(super) async fn read_answer(
        &self,
    ) -> Result<Arc<HookAnswer>, Arc<HookError>> {
        self.answer.read().await
    }

    /// Waits for the hook that `from` names and gives the output as a secret,
    /// or `None`, with a warning, when the hook failed or wrote no such
    /// output.
    pub(super) async fn read_secret_output(
        &self,
        from: &HookOutput,
    ) -> Option<SecretString> {
        let hook = BTreeSet::from([from.hook.clone()]);
        let written = self.running.wait_for_outputs(&hook).await;
        let written = written
            .inspect_err(|error| tracing::warn!(%error, "no hook output"))
            .ok()?;
        let name = EntryName::from(from.output.as_str());
        let found = written.get(&name).filter(|value| !value.is_empty());
        if found.is_none() {
            tracing::warn!("no `{from}` from the plan hook; the run's token");
        }
        found.map(|value| SecretString::from(value.clone()))
    }

    /// Runs the hooks' post steps, once the hooks have finished, and warns
    /// about each that failed.
    pub(super) async fn finish_posts(&self, status: ConditionStatus) {
        self.running.close_waiting_holds();
        let posts = self.running.finish_posts(status).await;
        let failed = posts.iter().filter_map(|post| match &post.result {
            PostResult::Failed(reason) => Some((&post.capability, reason)),
            PostResult::Succeeded | PostResult::Skipped => None,
        });
        failed.for_each(|(hook, reason)| {
            tracing::warn!("post step of plan hook `{hook}` failed: {reason}");
        });
    }
}
