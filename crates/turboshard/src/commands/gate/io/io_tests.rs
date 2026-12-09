//! The gate's newer-run lookup.

pub(crate) mod helpers;

use rstest::rstest;
use turboshard_plan::RunId;

use self::helpers::GateStep;
use super::same_workflow::SameWorkflow;
use crate::commands::commands_tests::helpers::run_case_on_runtime;
use crate::commands::gate::JobCount;
use crate::commands::gate::job_results::{JobResult, JobResults};
use crate::commands::gate::verdict::{GateVerdict, NewerRun};
use crate::environment::ProcessEnvironment;
use crate::github::NewestRuns;
use crate::lib_tests::helpers::hosted_step_variables;

#[rstest]
#[case::no_runs(&[], 3, NewerRun::Absent)]
#[case::a_higher_run(&[5], 3, NewerRun::Exists)]
#[case::the_next_run(&[4], 3, NewerRun::Exists)]
#[case::only_this_run(&[3], 3, NewerRun::Absent)]
#[case::only_older_runs(&[1, 2], 5, NewerRun::Absent)]
#[case::a_higher_run_among_others(&[2, 9, 4], 5, NewerRun::Exists)]
fn a_cancelled_run_passes_only_when_a_newer_run_exists(
    #[case] ids: &[u64],
    #[case] this: u64,
    #[case] newer: NewerRun,
) {
    let step = GateStep::open();
    let mut listing = step.serve_listing(ids);
    let environment = step.environment(&step.pull_request_variables(this));
    let results = JobResults(vec![JobResult::Cancelled; 2]);
    let lookup = async || environment.find_newer_run().await;
    let judged = GateVerdict::judge_jobs(&results, JobResult::Success, lookup);
    let verdict = run_case_on_runtime(judged).unwrap().unwrap();
    let jobs = JobCount(2);
    let wanted = match newer {
        NewerRun::Exists => GateVerdict::Replaced(jobs),
        NewerRun::Absent => GateVerdict::CancelledWithNoNewerRun(jobs),
    };
    assert_eq!(verdict, wanted);
    assert_eq!(listing.calls(), 1);
    listing.delete();
}

const WORKFLOW: &str = "o/r/.github/workflows/c.yml@r";

#[rstest]
#[case::push(None, "main", "main")]
#[case::pull_request(Some("feat"), "7/merge", "feat")]
#[case::blank_head_takes_the_ref(Some(""), "main", "main")]
fn the_newer_run_query_takes_the_head_or_else_the_ref_name(
    #[case] head: Option<&str>,
    #[case] ref_name: &str,
    #[case] branch: &str,
) {
    let mut environment =
        ProcessEnvironment::from_pairs(hosted_step_variables([])).unwrap();
    environment.guaranteed.run_id = RunId(7);
    environment.guaranteed.workflow_ref = WORKFLOW.to_owned();
    environment.guaranteed.event_name = "push".to_owned();
    environment.guaranteed.ref_name = ref_name.to_owned();
    environment.run.head_ref = head.map(str::to_owned);
    let same = SameWorkflow::from(&environment);
    assert_eq!(same.this, RunId(7));
    assert_eq!(same.query.workflow.as_str(), "c.yml");
    assert_eq!(same.query.branch.as_deref(), Some(branch));
    assert_eq!(same.query.event.as_deref(), Some("push"));
    assert_eq!(same.query.newest, Some(NewestRuns(10)));
}
