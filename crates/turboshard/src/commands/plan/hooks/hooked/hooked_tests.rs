//! The race between the hooks' answer and the planning work, in each order.

use std::collections::BTreeMap;
use std::sync::Arc;

use rstest::rstest;

use super::{Hooked, PendingAnswer};
use crate::commands::plan::hooks::answer::{
    DeferTarget, HookAnswer, HookVerdict,
};
use crate::commands::plan::hooks::error::HookError;
use crate::commands::plan::hooks::plan_stop::PlanStop;

/// How the answer ends: it lets the plan go on, stops it, or fails.
#[derive(Clone, Copy)]
enum Ends {
    Proceeds,
    Stops,
    Fails,
}

/// Which finishes first, the answer or the work.
#[derive(Clone, Copy)]
enum First {
    Answer,
    Work,
}

/// Gives the answer after `turns` yields to the runtime.
fn answer_after(turns: usize, ends: Ends) -> PendingAnswer {
    PendingAnswer::from_future(async move {
        for _ in 0..turns {
            tokio::task::yield_now().await;
        }
        match ends {
            Ends::Proceeds => Ok(Arc::new(HookAnswer {
                verdict: HookVerdict::Proceed,
                defer_to: DeferTarget::Nobody,
                passed: BTreeMap::new(),
            })),
            Ends::Stops => Ok(Arc::new(HookAnswer {
                verdict: HookVerdict::Stop(PlanStop::Skip(String::from("x"))),
                defer_to: DeferTarget::Nobody,
                passed: BTreeMap::new(),
            })),
            Ends::Fails => Err(Arc::new(HookError::Failed(String::from("no")))),
        }
    })
}

#[rstest]
#[case::answer_first_and_proceeds(First::Answer, Ends::Proceeds, "planned")]
#[case::answer_first_and_stops(First::Answer, Ends::Stops, "stopped")]
#[case::answer_first_and_fails(First::Answer, Ends::Fails, "failed")]
#[case::work_first_and_proceeds(First::Work, Ends::Proceeds, "planned")]
#[case::work_first_and_stops(First::Work, Ends::Stops, "stopped")]
#[case::work_first_and_answer_fails(First::Work, Ends::Fails, "failed")]
#[tokio::test(flavor = "multi_thread")]
async fn the_plan_goes_on_or_stops_whichever_finishes_first(
    #[case] first: First,
    #[case] ends: Ends,
    #[case] expected: &str,
) {
    let (answer_turns, work_turns) = match first {
        First::Answer => (0, 5),
        First::Work => (5, 0),
    };
    let answer = answer_after(answer_turns, ends);
    let work = async move {
        for _ in 0..work_turns {
            tokio::task::yield_now().await;
        }
        Ok(7)
    };
    let raced = answer.race_with(work).await;
    let seen = match raced {
        Ok(Hooked::Planned { done, .. }) => {
            assert_eq!(done, 7);
            "planned"
        }
        Ok(Hooked::Stopped { .. }) => "stopped",
        Err(_) => "failed",
    };
    assert_eq!(seen, expected);
}

#[tokio::test(flavor = "multi_thread")]
async fn work_that_fails_fails_the_race() {
    let answer = answer_after(0, Ends::Proceeds);
    let work = async { Err::<(), _>(eyre::eyre!("hashing failed")) };
    assert!(answer.race_with(work).await.is_err());
}
