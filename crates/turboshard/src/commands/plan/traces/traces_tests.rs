//! What the plan says of the traces, and which traces it carries forward.

use std::collections::BTreeMap;

use rstest::rstest;
use turboshard_plan::{
    PlanRequest, RunAttempt, RunId, ShardName, TaskKey, TracedTask,
};
use turboshard_turbo::{
    MissKind, StoredTrace, Trace, TraceIdentity, TraceMiss, TraceVersion,
};

use super::*;
use crate::commands::plan::plan_tests::helpers::plan_workspaces::{
    PlanCase, SINGLE,
};

/// Builds the key of a task of package `name`.
fn key(name: &str) -> TaskKey {
    format!("{name}#test").parse().unwrap()
}

/// A trace of the task that `run` recorded.
fn build_trace(name: &str, run: u64) -> Trace {
    Trace {
        version: TraceVersion::Four,
        identity: TraceIdentity {
            task: key(name),
            task_hash: None,
            weak_key: None,
            portable_key: None,
            run: RunId(run),
            attempt: RunAttempt(1),
            shard: ShardName::from("s"),
        },
        paths: Vec::new(),
        reads: Vec::new(),
        listings: Vec::new(),
        searched: Vec::new(),
        absent: Vec::new(),
        hidden: Vec::new(),
        links: Vec::new(),
        runner_manifest: None,
        executables: Vec::new(),
    }
}

/// An outcome where `a` and `b` matched, `c` changed a file, `d` had no
/// candidate, and `e` hit the cache with a trace recorded at its hash.
fn build_outcome(mode: TraceSkip) -> TraceOutcome {
    let findings = TraceFindings {
        matched: [
            (
                key("a"),
                StoredTrace::store_trace(&build_trace("a", 1)).unwrap(),
            ),
            (
                key("b"),
                StoredTrace::store_trace(&build_trace("b", 2)).unwrap(),
            ),
        ]
        .into(),
        missed: [
            (
                key("c"),
                TraceMiss {
                    kind: MissKind::FileChanged,
                    detail: "src/a.ts".to_owned(),
                },
            ),
            (key("d"), TraceMiss::without_detail(MissKind::NoCandidate)),
        ]
        .into(),
        changed: BTreeMap::new(),
        refreshed: vec![
            StoredTrace::store_trace(&build_trace("e", 3)).unwrap(),
        ],
    };
    TraceOutcome { mode, findings }
}

/// A plan whose traced tasks are `a` and `b`, at 100 s and 50 s.
fn build_plan() -> ShardPlan {
    let mut plan = PlanRequest::default().plan_shards().unwrap();
    plan.traced = vec![
        TracedTask {
            id: key("a"),
            weight: Duration::from_secs(100),
        },
        TracedTask {
            id: key("b"),
            weight: Duration::from_secs(50),
        },
    ];
    plan
}

#[rstest]
#[case::shadow_reports_what_it_would_skip(
    TraceSkip::Shadow,
    &[
        "traces: would skip 2 of 4 missed tasks (150 s of 0 s planned)",
        "traces: misses: no candidate 1, file changed 1",
        "traces: file changed: src/a.ts 1",
    ],
)]
#[case::on_reports_what_it_skipped(
    TraceSkip::On,
    &[
        "traces: skipped 2 of 4 missed tasks (150 s of 150 s planned)",
        "traces: misses: no candidate 1, file changed 1",
        "traces: file changed: src/a.ts 1",
    ],
)]
#[case::off_says_nothing(TraceSkip::Off, &[])]
fn the_summary_counts_what_traces_skip_and_why_the_rest_run(
    #[case] mode: TraceSkip,
    #[case] wanted: &[&str],
) {
    let outcome = build_outcome(mode);
    assert_eq!(outcome.describe_summary(&build_plan()), wanted);
}

#[rstest]
#[case::on_carries_the_skipped_and_the_refreshed(
    TraceSkip::On,
    &["a", "b", "e"],
)]
#[case::shadow_carries_only_the_refreshed(TraceSkip::Shadow, &["e"])]
fn the_traces_carried_forward_are_those_the_run_does_not_record_again(
    #[case] mode: TraceSkip,
    #[case] wanted: &[&str],
) {
    let carried = build_outcome(mode).list_carried(&build_plan());
    let tasks: Vec<String> = carried
        .iter()
        .map(|trace| trace.identity().task.package.0.clone())
        .collect();
    assert_eq!(tasks, wanted);
}

#[test]
fn the_planner_is_told_the_matched_tasks_and_the_mode() {
    let matches = build_outcome(TraceSkip::On).to_matches();
    assert_eq!(matches.mode, TraceSkip::On);
    assert_eq!(matches.matched, [key("a"), key("b")].into());
}

#[test]
fn a_cache_that_refuses_the_carried_traces_only_warns() {
    let case = PlanCase::open(&SINGLE);
    let ((), logged) =
        case.run_with_closed_cache(|cache, environment| async move {
            build_outcome(TraceSkip::On)
                .report_and_carry(&build_plan(), &cache, &environment)
                .await;
        });
    assert!(
        logged.contains("couldn't carry the traces forward"),
        "{logged}"
    );
}

#[test]
fn the_summary_names_the_paths_that_block_skips() {
    let untracked = |path: &str| TraceMiss {
        kind: MissKind::UntrackedRead,
        detail: path.to_owned(),
    };
    let misses = [
        "domains/admin/generated/enums/a.ts",
        "domains/admin/generated/enums/b.ts",
        "domains/admin/generated/enums/c/d.ts",
        "apps/site/dist/server/a.js",
    ];
    let outcome = TraceOutcome {
        mode: TraceSkip::Shadow,
        findings: TraceFindings {
            missed: misses
                .iter()
                .enumerate()
                .map(|(at, path)| (key(&format!("p{at}")), untracked(path)))
                .collect(),
            ..TraceFindings::default()
        },
    };
    let lines = outcome.describe_summary(&build_plan());
    assert_eq!(
        lines.last().unwrap(),
        "traces: untracked read: domains/admin/generated/enums 3, \
         apps/site/dist/server 1"
    );
}
