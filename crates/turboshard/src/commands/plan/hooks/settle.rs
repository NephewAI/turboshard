//! The wait for every hook and the reading of what they wrote.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use futures::future::join_all;
use turboshard_plan::{CapName, RunId};
use turboshard_setups::RunningSetups;

use super::PlanHooks;
use super::answer::HookAnswer;
use super::error::HookError;
use crate::commands::plan::phase_timer::PhaseTimer;

impl PlanHooks {
    /// Waits for every hook, logs how long each took, and reads what they
    /// wrote: the hooks in name order, a later hook's write winning.
    pub(super) async fn settle_answer(
        running: RunningSetups,
        names: BTreeSet<CapName>,
        input: Option<RunId>,
    ) -> Result<Arc<HookAnswer>, Arc<HookError>> {
        let ran = names.iter().map(|name| {
            let only = BTreeSet::from([name.clone()]);
            let running = &running;
            async move {
                let waiting = running.wait_for_outputs(&only);
                let what = format!("ran plan hook `{name}`");
                PhaseTimer::time_future(what, waiting).await
            }
        });
        let merged = join_all(ran).await.into_iter().try_fold(
            BTreeMap::new(),
            |mut all, outputs| {
                all.extend(outputs.map_err(HookError::Step)?);
                Ok(all)
            },
        );
        merged
            .and_then(|outputs| HookAnswer::read_outputs(outputs, input))
            .map(Arc::new)
            .map_err(Arc::new)
    }
}
