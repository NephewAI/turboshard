//! What the gate reports of a failed run, and what it needs to.

use bolero::check;

use super::support::{CaseError, FailingTask, RunFacts};
use crate::actions::api::NewestRuns;
use crate::commands::gate::WhyFailed;
use crate::environment::ProcessEnvironment;
use crate::tests::support::hosted_step_variables;
use turboshard_setups::protocol::{ProtocolError, RunnerProtocol};

#[test]
fn every_failed_task_is_one_annotation_naming_it_and_its_first_error() {
    check!().with_type::<Vec<FailingTask>>().for_each(|failed| {
        let whys = failed
            .iter()
            .map(FailingTask::explain_task_failure)
            .collect();
        let mut protocol =
            RunnerProtocol::new(Vec::new(), Vec::new(), Vec::new(), Vec::new());
        WhyFailed(whys).publish_summary(&mut protocol)?;
        let log = protocol.into_parts().log;
        let expected: String =
            failed.iter().map(FailingTask::error_line).collect();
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
            let given = RunFacts(*mask);
            let mut environment =
                ProcessEnvironment::from_pairs(hosted_step_variables([]))?;
            given.apply_to_run(&mut environment.run);
            let found =
                super::super::same_workflow::SameWorkflow::from_run_context(
                    &environment.run,
                );
            let newest = found.as_ref().ok().map(|same| same.query.newest);
            assert_eq!(found.is_ok(), given.is_enough());
            let wanted = given.is_enough().then_some(Some(NewestRuns(10)));
            assert_eq!(newest, wanted);
            Ok::<(), CaseError>(())
        });
}
