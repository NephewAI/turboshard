//! The setup and cancel lines of the log.

use std::collections::BTreeSet;

use bolero::check;
use bolero_generator::{TypeGenerator, produce};
use turboshard_plan::{CapName, DurationMillis};

use super::super::{Cancelling, Failures, RunLog, SetupLines};
use crate::actions::setups::{PostOutcome, PostResult, StepId, Timing};
use crate::environment::{EventName, RunId};
use crate::tests::support::Stopped;

/// When one setup started and was ready.
#[derive(Debug, Clone, TypeGenerator)]
struct Ready {
    /// The setup.
    setup: CapName,
    /// When it started.
    began: DurationMillis,
    /// When it was ready.
    done: DurationMillis,
}

/// The setups a shard turns on and when each was ready.
#[derive(Debug, Clone, TypeGenerator)]
struct Setups {
    /// The setups it starts, which also have post steps.
    #[generator(produce::<BTreeSet<_>>().with().len(0usize..=3))]
    on: BTreeSet<CapName>,
    /// When each started and was ready.
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    timed: Vec<Ready>,
}

/// The run a failed shard cancels.
#[derive(Debug, Clone, TypeGenerator)]
struct Cancel {
    /// The run.
    run: u64,
    /// Its event.
    event: String,
    /// How many tasks failed.
    failed: u8,
}

impl Setups {
    /// The timings, as the setups report them.
    fn timings(&self) -> Vec<Timing> {
        let timing = |each: &Ready| Timing {
            capability: each.setup.clone(),
            started: each.began,
            ready: each.done,
        };
        self.timed.iter().map(timing).collect()
    }

    /// A post step that passed for each setup.
    fn posts(&self) -> Vec<PostOutcome> {
        let post = |capability: &CapName| PostOutcome {
            capability: capability.clone(),
            action: StepId::from("post"),
            result: PostResult::Succeeded,
        };
        self.on.iter().map(post).collect()
    }

    /// The lines the setups write: started, each ready, posts.
    fn lines(&self) -> usize {
        let each = usize::from(!self.on.is_empty());
        [each, self.timed.len(), each].iter().sum()
    }
}

#[test]
fn setup_and_cancel_lines_name_their_capabilities_and_the_run() {
    check!()
        .with_type::<(Setups, Cancel)>()
        .for_each(|(setups, cancel)| {
            let cancelling = Cancelling {
                run: RunId(cancel.run),
                event: EventName::from(cancel.event.as_str()),
            };
            let mut out = Vec::new();
            let mut log = RunLog::new(&mut out);
            SetupLines(&mut log).started(&setups.on);
            SetupLines(&mut log).ready(&setups.timings());
            SetupLines(&mut log).posts(&setups.posts());
            let failures = Failures(usize::from(cancel.failed));
            log.finished(failures, Some(&cancelling));
            assert!(format!("{log:?}").starts_with("RunLog"));
            let text = String::from_utf8_lossy(&out);
            let inside = Stopped::of(&text).inside;
            assert_eq!(inside.len(), setups.lines().saturating_add(1));
            let last = inside.last().copied().unwrap_or_default();
            let named = format!("cancelling run {} ", cancel.run);
            assert_eq!(last.contains(&named), cancel.failed > 0);
        });
}
