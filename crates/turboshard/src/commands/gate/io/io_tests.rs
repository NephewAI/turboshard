//! The gate's failure summary and newer-run lookup.

pub(crate) mod helpers;

use rstest::rstest;
use turboshard_plan::{RunId, ShardName};
use turboshard_setups::RunContext;
use turboshard_setups::protocol::{EntryFile, NameComparison, RunnerProtocol};

use self::helpers::{FailedList, GateStep};
use super::same_workflow::SameWorkflow;
use super::{TaskFailure, WhyFailed};
use crate::commands::commands_tests::helpers::run_case_on_runtime;
use crate::commands::gate::JobCount;
use crate::commands::gate::job_results::{JobResult, JobResults};
use crate::commands::gate::verdict::{GateVerdict, NewerRun};
use crate::environment::ProcessEnvironment;
use crate::github::NewestRuns;
use crate::lib_tests::helpers::hosted_step_variables;

const SOME_FAILED: FailedList =
    Some(&[("p0#check", "boom"), ("p1#build", "a | b")]);
const EMPTY_LIST: FailedList = Some(&[]);
const ONE_FAILED: FailedList = Some(&[("p2#check", "")]);
const THIRD_FAILED: FailedList = Some(&[("p3#lint", "x")]);

#[rstest]
#[case::plan_never_stored("not_planned", false, &[SOME_FAILED])]
#[case::no_shards("no_shards", true, &[])]
#[case::shard_stored_no_list("no_list", true, &[None])]
#[case::shard_stored_empty_list("empty_list", true, &[EMPTY_LIST])]
#[case::one_failed_shard("one_shard", true, &[SOME_FAILED])]
#[case::some_shards_stored_nothing("mixed", true, &[None, SOME_FAILED, None])]
#[case::three_shards_of_each_shape(
    "three_shards", true, &[SOME_FAILED, ONE_FAILED, THIRD_FAILED]
)]
fn the_failure_summary_names_exactly_the_stored_failed_tasks(
    #[case] name: &str,
    #[case] planned: bool,
    #[case] shards: &[FailedList],
) {
    let step = GateStep::open();
    step.store_run(planned, shards);
    let environment = step.environment(&[]);
    let why = run_case_on_runtime(environment.explain_failed_run());
    let why = why.unwrap().expect("the failures are explained");
    let outputs: EntryFile = step.read_file("output").parse().unwrap();
    let latest = outputs.latest_values(NameComparison::IgnoreCase);
    let failed = latest.get("failed").map(ToString::to_string);
    let summary = step.read_file("summary");
    insta::assert_snapshot!(
        name,
        format!("{summary}\nfailed output: {failed:?}\n{}", why.0.len())
    );
}

#[rstest]
#[case::none("none", &[])]
#[case::with_an_error("error", &[("p#check", "boom")])]
#[case::without_an_error("no_error", &[("p#check", "")])]
#[case::odd_characters(
    "odd",
    &[("a#b", "line\nbreak 100% ::notice::"), ("c#d", "x")]
)]
fn every_failed_task_is_one_annotation_naming_it_and_its_first_error(
    #[case] name: &str,
    #[case] failed: &[(&str, &str)],
) {
    let whys = failed.iter().map(|(task, error)| TaskFailure {
        task: task.parse().unwrap(),
        shard: ShardName::from("s0"),
        runner: String::from("pool · ubuntu"),
        error: (*error).to_owned(),
    });
    let mut protocol =
        RunnerProtocol::new(Vec::new(), Vec::new(), Vec::new(), Vec::new());
    WhyFailed(whys.collect())
        .publish_summary(&mut protocol)
        .unwrap();
    insta::assert_snapshot!(name, String::from_utf8_lossy(&protocol.log));
}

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

/// The facts of a run that the newer-run query reads, each set or not.
#[derive(Clone, Copy)]
struct RunFacts {
    run_id: Option<u64>,
    workflow: Option<&'static str>,
    event: Option<&'static str>,
    head: Option<&'static str>,
    branch: Option<&'static str>,
}

/// A push to `main` of run 7, which has every fact the query needs.
const PUSH: RunFacts = RunFacts {
    run_id: Some(7),
    workflow: Some(WORKFLOW),
    event: Some("push"),
    head: None,
    branch: Some("main"),
};

impl RunFacts {
    /// Builds the run context that has these facts.
    fn build_run(self) -> RunContext {
        let mut environment =
            ProcessEnvironment::from_pairs(hosted_step_variables([])).unwrap();
        let run = &mut environment.run;
        run.run_id = self.run_id.map(RunId);
        run.workflow_ref = self.workflow.map(str::to_owned);
        run.event_name = self.event.map(str::to_owned);
        run.head_ref = self.head.map(str::to_owned);
        run.ref_name = self.branch.map(str::to_owned);
        environment.run
    }
}

#[rstest]
#[case::push(PUSH, Ok("main"))]
#[case::pull_request(
    RunFacts { head: Some("feat"), branch: None, ..PUSH },
    Ok("feat")
)]
#[case::head_beats_the_ref(RunFacts { head: Some("feat"), ..PUSH }, Ok("feat"))]
#[case::blank_head_takes_the_ref(
    RunFacts { head: Some(""), ..PUSH },
    Ok("main")
)]
#[case::no_run_id(RunFacts { run_id: None, ..PUSH }, Err("GITHUB_RUN_ID"))]
#[case::no_workflow(
    RunFacts { workflow: None, ..PUSH },
    Err("GITHUB_WORKFLOW_REF")
)]
#[case::no_event(RunFacts { event: None, ..PUSH }, Err("GITHUB_EVENT_NAME"))]
#[case::no_branch(RunFacts { branch: None, ..PUSH }, Err("GITHUB_REF_NAME"))]
#[case::blank_head_and_no_ref(
    RunFacts { head: Some(""), branch: None, ..PUSH },
    Err("GITHUB_REF_NAME")
)]
fn the_newer_run_query_needs_the_runs_workflow_event_and_branch(
    #[case] facts: RunFacts,
    #[case] wanted: Result<&str, &str>,
) {
    let found = SameWorkflow::try_from(&facts.build_run());
    match (found, wanted) {
        (Ok(same), Ok(branch)) => {
            assert_eq!(same.this, RunId(7));
            assert_eq!(same.query.workflow.as_str(), "c.yml");
            assert_eq!(same.query.branch.as_deref(), Some(branch));
            assert_eq!(same.query.event.as_deref(), Some("push"));
            assert_eq!(same.query.newest, Some(NewestRuns(10)));
        }
        (Err(error), Err(missing)) => {
            assert!(error.to_string().contains(missing), "{error}");
        }
        (found, wanted) => {
            panic!("{:?} against {wanted:?}", found.map(|same| same.this))
        }
    }
}
