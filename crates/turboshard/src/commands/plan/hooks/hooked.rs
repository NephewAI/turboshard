//! How a plan goes while its hooks run, and the race between them and the
//! planning work.

use std::future::Future;
use std::sync::Arc;

use futures::FutureExt as _;
use futures::future::{Either, select};

use super::answer::{HookAnswer, HookVerdict};
use super::error::HookError;
use super::plan_stop::PlanStop;
use super::{PlanHooks, SharedAnswer};

/// How a plan went while its hooks ran.
pub(in crate::commands::plan) enum Hooked<Done> {
    /// The hooks let the plan go on, and the planning work is done.
    Planned {
        /// What the planning work gave.
        done: Done,
        /// What the hooks said.
        answer: Arc<HookAnswer>,
    },
    /// A hook stopped the plan before the planning work finished.
    Stopped {
        /// Why the plan holds nothing.
        stop: PlanStop,
        /// What the hooks said.
        answer: Arc<HookAnswer>,
    },
}

impl<Done> Hooked<Done> {
    /// Judges the answer once the work is done.
    fn judge_after_work(done: Done, answer: Arc<HookAnswer>) -> Self {
        match &answer.verdict {
            HookVerdict::Stop(stop) => Self::Stopped {
                stop: stop.clone(),
                answer,
            },
            HookVerdict::Proceed => Self::Planned { done, answer },
        }
    }

    /// Stops at once when the answer says so, and else waits for the work.
    async fn finish_after_answer(
        answer: Arc<HookAnswer>,
        work: impl Future<Output = eyre::Result<Done>>,
    ) -> eyre::Result<Self> {
        match &answer.verdict {
            HookVerdict::Stop(stop) => Ok(Self::Stopped {
                stop: stop.clone(),
                answer,
            }),
            HookVerdict::Proceed => {
                work.await.map(|done| Self::Planned { done, answer })
            }
        }
    }
}

impl PlanHooks {
    /// Runs `work` at the same time as the hooks; see
    /// [`PendingAnswer::race_with`].
    pub(in crate::commands::plan) async fn race_with<Done>(
        &self,
        work: impl Future<Output = eyre::Result<Done>>,
    ) -> eyre::Result<Hooked<Done>> {
        self.answer.race_with(work).await
    }
}

/// What every hook decided, once all of them have finished; every clone waits
/// for the same answer.
#[derive(Clone)]
pub(super) struct PendingAnswer(SharedAnswer);

impl PendingAnswer {
    /// Shares the future that settles the hooks' answer.
    pub(super) fn from_future(
        settling: impl Future<Output = Result<Arc<HookAnswer>, Arc<HookError>>>
        + Send
        + 'static,
    ) -> Self {
        Self(settling.boxed().shared())
    }

    /// Waits for the answer.
    pub(super) async fn read(&self) -> Result<Arc<HookAnswer>, Arc<HookError>> {
        self.0.clone().await
    }

    /// Runs `work` at the same time as the hooks. When the hooks stop the
    /// plan first, `work` is dropped unfinished; otherwise the plan waits for
    /// both.
    pub(super) async fn race_with<Done>(
        &self,
        work: impl Future<Output = eyre::Result<Done>>,
    ) -> eyre::Result<Hooked<Done>> {
        let racing = select(self.0.clone(), Box::pin(work)).await;
        match racing {
            Either::Left((answer, work)) => {
                Hooked::finish_after_answer(answer?, work).await
            }
            Either::Right((done, answer)) => {
                Ok(Hooked::judge_after_work(done?, answer.await?))
            }
        }
    }
}

#[cfg(test)]
mod hooked_tests;
