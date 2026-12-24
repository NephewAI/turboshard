//! Plan hooks that start once the traces are judged, and say which tasks the
//! changed files cannot affect.

use std::path::PathBuf;

use rstest::rstest;
use serde_json::{Value, json};
use turboshard_turbo::Trace;

use super::helpers::plan_workspaces::{
    PlanCase, PlanOutcome, PlanSetup, SINGLE,
};
use super::helpers::{READ_FILE, RECORDED, record_trace};

const BOTH: &[&str] = &["p0#build", "p0#test"];

/// Gives a script that answers with the listed tasks for which the JavaScript
/// expression `picks` holds.
fn answer_with(picks: &str) -> String {
    format!(
        "node -e 'const all = require(process.env.TURBOSHARD_CHANGED_TASKS); \
         const ids = all.map((each) => each.task).filter((id) => {picks}); \
         console.log(\"unaffected=\" + JSON.stringify(ids))' \
         >> \"$GITHUB_OUTPUT\""
    )
}

/// Writes a config that skips traced tasks and runs `script` once files that
/// traces read have changed.
fn write_hook(case: &PlanCase, script: &str) {
    case.write_config(&format!(
        "traces: {{record: \"1/1\", skip: on}}\nplan-hooks:\n  reach:\n    \
         when: traces-changed\n    steps:\n      - run: |\n          {script}\n"
    ));
}

/// Plans run `RECORDED` and stores a trace of each of its tasks.
fn record_run(case: &PlanCase) -> Vec<Trace> {
    let first = case.plan(&PlanSetup::for_run(RECORDED));
    let shards = first.file["shards"].as_array().expect("shards");
    let traces: Vec<Trace> = shards
        .iter()
        .flat_map(|shard| shard["tasks"].as_array().expect("tasks"))
        .map(|task| record_trace(case, task))
        .collect();
    case.store_traces(RECORDED, &traces);
    traces
}

/// Edits the file that the traces read, and plans with the recorded run as the
/// newest one.
fn plan_edited(case: &PlanCase) -> PlanOutcome {
    case.serve_recent(&[RECORDED]);
    case.write(READ_FILE, "edited\n");
    case.plan(&PlanSetup::for_run(RECORDED + 1))
}

#[rstest]
#[case::every_task(&answer_with("true"), &[], "2 of 2 changed tasks")]
#[case::one_task(
    &answer_with("id.endsWith(\"#test\")"),
    &["p0#build"],
    "1 of 2 changed tasks"
)]
#[case::no_task(&answer_with("false"), BOTH, "0 of 2 changed tasks")]
#[case::nothing_at_all("true", BOTH, "0 of 2 changed tasks")]
#[case::an_empty_answer(
    "echo unaffected= >> \"$GITHUB_OUTPUT\"",
    BOTH,
    "0 of 2 changed tasks"
)]
#[case::no_list(
    "echo unaffected=p0#build >> \"$GITHUB_OUTPUT\"",
    BOTH,
    "is no JSON list of task ids"
)]
#[case::a_task_it_was_not_asked_about(
    "echo 'unaffected=[\"other#test\"]' >> \"$GITHUB_OUTPUT\"",
    BOTH,
    "names `other#test`"
)]
#[case::a_failing_step(
    &format!("{}\n          exit 3", answer_with("true")),
    BOTH,
    "plan hook `reach` is ignored"
)]
fn a_task_runs_unless_the_hook_says_the_changes_cannot_affect_it(
    #[case] script: &str,
    #[case] planned: &[&str],
    #[case] logged: &str,
) {
    let case = PlanCase::open(&SINGLE);
    write_hook(&case, script);
    record_run(&case);
    let outcome = plan_edited(&case);
    assert_eq!(outcome.planned_ids(), planned);
    assert!(outcome.phases.contains(logged), "{}", outcome.phases);
}

#[test]
fn the_hook_reads_where_each_task_is_and_what_changed() {
    let case = PlanCase::open(&SINGLE);
    let copy = case.write_temp("copy.json", "");
    let script = format!("cp \"$TURBOSHARD_CHANGED_TASKS\" {}", copy.display());
    write_hook(&case, &script);
    let traces = record_run(&case);
    plan_edited(&case);
    let text = std::fs::read_to_string(copy).expect("read the copy");
    let listed: Value = serde_json::from_str(&text).expect("a list");
    let mut wanted: Vec<Value> = traces
        .iter()
        .map(|trace| {
            json!({
                "task": trace.identity.task,
                "directory": "packages/p0",
                "hash": trace.identity.task_hash,
                "changed": [READ_FILE],
            })
        })
        .collect();
    wanted.sort_by_key(|task| task["task"].to_string());
    assert_eq!(listed, Value::Array(wanted));
}

#[test]
fn an_unaffected_task_carries_the_trace_it_recorded() {
    let case = PlanCase::open(&SINGLE);
    write_hook(&case, &answer_with("true"));
    let mut traces = record_run(&case);
    plan_edited(&case);
    let mut carried = case.read_carried_traces(RECORDED + 1);
    let name = |trace: &Trace| trace.identity.task.to_string();
    traces.sort_by_key(name);
    carried.sort_by_key(name);
    assert_eq!(carried, traces);
}

/// Edits the file that the traces read and plans run `run` with a hook that
/// fails, so the run sets out to do both tasks.
fn plan_failing(case: &PlanCase, run: u64) {
    case.write(READ_FILE, "edited\n");
    write_hook(case, "exit 1");
    case.plan(&PlanSetup::for_run(run));
}

/// Writes a hook that names every task, and gives the empty file in which it
/// notes that it started.
fn write_noting_hook(case: &PlanCase) -> PathBuf {
    let note = case.write_temp("started.txt", "");
    let answer = answer_with("true");
    let script = format!("echo x > {}\n          {answer}", note.display());
    write_hook(case, &script);
    note
}

#[rstest]
#[case::nothing_changed(|_: &PlanCase| {}, 1, &[RECORDED], (false, true))]
#[case::the_changes_are_new(
    |case: &PlanCase| case.write(READ_FILE, "edited\n"),
    1,
    &[RECORDED],
    (true, true)
)]
#[case::a_recent_run_planned_the_same(
    |case: &PlanCase| plan_failing(case, RECORDED + 1),
    1,
    &[RECORDED + 1, RECORDED],
    (false, false)
)]
#[case::the_last_attempt_planned_the_same(
    |case: &PlanCase| plan_failing(case, RECORDED + 2),
    2,
    &[RECORDED],
    (false, false)
)]
#[case::the_last_attempts_plan_is_unreadable(
    |case: &PlanCase| {
        case.write(READ_FILE, "edited\n");
        case.store_plan(RECORDED + 2, &json!("no plan"));
    },
    2,
    &[RECORDED],
    (false, false)
)]
fn the_hook_starts_only_for_changes_that_no_run_has_tried(
    #[case] arrange: fn(&PlanCase),
    #[case] attempt: u32,
    #[case] recent: &[u64],
    #[case] started_and_skipped: (bool, bool),
) {
    let case = PlanCase::open(&SINGLE);
    write_noting_hook(&case);
    record_run(&case);
    arrange(&case);
    let note = write_noting_hook(&case);
    case.serve_recent(recent);
    let setup = PlanSetup::for_run(RECORDED + 2)
        .with_variable("GITHUB_RUN_ATTEMPT", &attempt.to_string());
    let outcome = case.plan(&setup);
    let started = !std::fs::read(note).expect("read the note").is_empty();
    let skipped = outcome.planned_ids().is_empty();
    assert_eq!(
        (started, skipped),
        started_and_skipped,
        "{}",
        outcome.phases
    );
}

#[test]
fn a_list_that_cannot_be_written_starts_no_hook() {
    let case = PlanCase::open(&SINGLE);
    let note = write_noting_hook(&case);
    record_run(&case);
    let list = note.with_file_name("changed-tasks.json");
    std::fs::create_dir(list).expect("put a directory in its place");
    let outcome = plan_edited(&case);
    assert_eq!(outcome.planned_ids(), BOTH);
    assert_eq!(std::fs::read_to_string(note).expect("read the note"), "");
}

#[test]
fn a_hook_with_the_plan_cannot_wait_for_one_after_the_traces() {
    let case = PlanCase::open(&SINGLE);
    case.write_config(concat!(
        "plan-hooks:\n  early:\n    steps:\n",
        "      - run: 'echo ${{ steps.late.outputs.x }}'\n",
        "  reach:\n    when: traces-changed\n    steps:\n",
        "      - { id: late, run: 'echo x=1 >> \"$GITHUB_OUTPUT\"' }\n",
    ));
    let failure = case.attempt_plan(&PlanSetup::for_run(1)).unwrap_err();
    let said = format!("{:#}", failure.report);
    assert!(said.contains("reads a step of `reach`"), "{said}");
}

#[test]
fn a_hook_after_the_traces_reads_a_step_of_one_with_the_plan() {
    let case = PlanCase::open(&SINGLE);
    let copy = case.write_temp("copy.txt", "");
    case.write_config(&format!(
        "traces: {{record: \"1/1\", skip: on}}\nplan-hooks:\n  early:\n    \
         steps:\n      - {{ id: facts, run: 'echo x=7 >> \"$GITHUB_OUTPUT\"' \
         }}\n  reach:\n    when: traces-changed\n    steps:\n      - run: \
         'echo ${{{{ steps.facts.outputs.x }}}} > {}'\n",
        copy.display()
    ));
    record_run(&case);
    plan_edited(&case);
    assert_eq!(std::fs::read_to_string(copy).expect("a copy"), "7\n");
}
