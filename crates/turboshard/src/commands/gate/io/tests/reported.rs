//! What the gate reports of a failed run, and what it needs to.

use std::sync::atomic::{AtomicUsize, Ordering};

use bolero::check;

use super::support::{CaseError, Failing, Given, Run};
use crate::actions::protocol::{Protocol, ProtocolError};
use crate::commands::gate::WhyFailed;
use crate::environment::Environment;

/// How many runs the quiet-step property reads.
static QUIET: AtomicUsize = AtomicUsize::new(4);

#[test]
fn every_failed_task_is_one_annotation_naming_it_and_its_first_error() {
    check!().with_type::<Vec<Failing>>().for_each(|failed| {
        let whys = failed.iter().map(Failing::why).collect();
        let mut protocol =
            Protocol::new(Vec::new(), Vec::new(), Vec::new(), Vec::new());
        WhyFailed(whys).publish(&mut protocol)?;
        let log = protocol.into_parts().log;
        let expected: String = failed.iter().map(Failing::line).collect();
        assert_eq!(String::from_utf8_lossy(&log), expected);
        Ok::<(), ProtocolError>(())
    });
}

#[test]
fn the_newer_run_query_needs_the_runs_workflow_event_and_branch() {
    check!()
        .with_generator(0_u8..64)
        .exhaustive()
        .for_each(|mask| {
            let given = Given(*mask);
            let environment = Environment::from_pairs(given.pairs())?;
            let found =
                super::super::same_workflow::SameWorkflow::of(&environment.run);
            assert_eq!(found.is_ok(), given.is_enough());
            Ok::<(), CaseError>(())
        });
}

#[test]
fn explaining_needs_the_runners_temp_and_writes_nowhere_without_its_files() {
    check!().with_type::<Run>().for_each(|run| {
        let spent =
            QUIET.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| {
                n.checked_sub(1)
            });
        if spent.is_err() {
            return Ok(());
        }
        run.explained_without_files()
    });
}
