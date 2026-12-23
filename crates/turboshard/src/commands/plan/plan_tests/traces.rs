//! Plans that read the traces recent runs stored and skip the tasks they hold
//! for.

use rstest::rstest;
use serde_json::Value;
use turboshard_plan::{RunAttempt, RunId, ShardName, TaskHashParts, TaskKey};
use turboshard_turbo::{
    BlobId, FileRead, PathIndex, TaskBasis, Trace, TraceIdentity, TraceVersion,
    WeakKey,
};

use super::helpers::plan_workspaces::{PlanCase, PlanSetup, SINGLE};

const RECORDED: u64 = 4001;
const READ_FILE: &str = "packages/p0/src/index.txt";

/// Builds the trace that run `RECORDED` made of the task `task`, which read
/// `READ_FILE` as the checkout holds it now.
fn record_trace(case: &PlanCase, task: &Value) -> Trace {
    let text = std::fs::read_to_string(case.checkout_root().join(READ_FILE))
        .expect("read the source");
    let blob: BlobId =
        serde_json::from_value(Value::String(hash_blob(&text))).expect("blob");
    let first_path: PathIndex = serde_json::from_value(0.into()).unwrap();
    let parts: TaskHashParts =
        serde_json::from_value(task["parts"].clone()).expect("parts");
    let basis = TaskBasis::from_parts(&parts);
    let id = task.get("id").and_then(Value::as_str).expect("an id");
    Trace {
        version: TraceVersion::Three,
        identity: TraceIdentity {
            task: id.parse::<TaskKey>().expect("a task key"),
            task_hash: None,
            weak_key: Some(WeakKey::derive_weak_key(&basis)),
            run: RunId(RECORDED),
            attempt: RunAttempt(1),
            shard: ShardName::from("shard"),
        },
        paths: vec![READ_FILE.to_owned()],
        reads: vec![FileRead(first_path, blob)],
        listings: Vec::new(),
        searched: Vec::new(),
        absent: Vec::new(),
        hidden: Vec::new(),
        links: Vec::new(),
        runner_manifest: None,
        executables: Vec::new(),
        resolutions: Vec::new(),
    }
}

/// Gives git's blob id of `text`.
fn hash_blob(text: &str) -> String {
    use std::io::Write as _;
    use std::process::{Command, Stdio};
    let mut child = Command::new("git")
        .args(["hash-object", "--stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn git");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(text.as_bytes())
        .expect("write");
    let out = child.wait_with_output().expect("hash");
    String::from_utf8(out.stdout)
        .expect("utf8")
        .trim()
        .to_owned()
}

#[rstest]
#[case::on_skips_the_matching_tasks(
    "on",
    true,
    false,
    (2, 2, 0),
    "skipped 2 of 2"
)]
#[case::shadow_only_says_so(
    "shadow",
    true,
    false,
    (2, 0, 2),
    "would skip 2 of 2"
)]
#[case::a_changed_file_keeps_the_tasks(
    "on",
    true,
    true,
    (0, 0, 2),
    "skipped 0 of 2"
)]
#[case::no_bundle_keeps_the_tasks(
    "on",
    false,
    false,
    (0, 0, 2),
    "skipped 0 of 2"
)]
fn a_task_whose_recent_trace_holds_is_skipped(
    #[case] skip: &str,
    #[case] stored: bool,
    #[case] changed: bool,
    #[case] wanted: (usize, u64, usize),
    #[case] logged: &str,
) {
    let case = PlanCase::open(&SINGLE);
    case.write_config(&format!("traces: {{record: \"1/1\", skip: {skip}}}\n"));
    let first = case.plan(&PlanSetup::for_run(RECORDED));
    let tasks: Vec<Value> = first.file["shards"]
        .as_array()
        .expect("shards")
        .iter()
        .flat_map(|shard| shard["tasks"].as_array().expect("tasks").clone())
        .collect();
    if stored {
        let traces: Vec<Trace> =
            tasks.iter().map(|t| record_trace(&case, t)).collect();
        case.store_traces(RECORDED, &traces);
    }
    case.serve_recent(&[RECORDED]);
    if changed {
        case.write(READ_FILE, "edited\n");
    }
    let second = case.plan(&PlanSetup::for_run(RECORDED + 1));
    let listed = second.file["traced"].as_array().map_or(0, Vec::len);
    let counted = second.file["skipped"]["traced"].as_u64().expect("count");
    let kept = second.planned_ids().len();
    assert_eq!((listed, counted, kept), wanted);
    assert_eq!(second.output("tasks"), wanted.2.to_string());
    assert!(second.phases.contains(logged), "{}", second.phases);
}

#[test]
fn the_plan_and_its_carried_traces_are_both_stored() {
    let case = PlanCase::open(&SINGLE);
    case.write_config("traces: {record: \"1/1\", skip: on}\n");
    let first = case.plan(&PlanSetup::for_run(RECORDED));
    let traces: Vec<Trace> = first.file["shards"]
        .as_array()
        .expect("shards")
        .iter()
        .flat_map(|shard| shard["tasks"].as_array().expect("tasks").clone())
        .map(|task| record_trace(&case, &task))
        .collect();
    case.store_traces(RECORDED, &traces);
    case.serve_recent(&[RECORDED]);
    let second = case.plan(&PlanSetup::for_run(RECORDED + 1));
    assert!(!second.phases.contains("carry"), "{}", second.phases);
    assert!(second.file["shards"].is_array(), "{}", second.file);
    assert_eq!(case.read_carried_traces(RECORDED + 1).len(), 2);
}

#[test]
fn a_checkout_git_cannot_read_matches_no_trace() {
    let case = PlanCase::open(&SINGLE);
    case.write_config("traces: {record: \"1/1\", skip: on}\n");
    std::fs::remove_dir_all(case.checkout_root().join(".git")).expect("rm");
    let planned = case.attempt_plan(&PlanSetup::for_run(RECORDED));
    let outcome = planned.expect("the plan succeeds");
    assert!(outcome.phases.contains("couldn't read the checkout"));
    let logged = [
        "traces: misses: no candidate 2",
        "traces: no candidate: build 1, test 1",
        "traces: still run: build 1 (10 s), test 1 (10 s)",
    ];
    for line in logged {
        assert!(outcome.phases.contains(line), "{}", outcome.phases);
    }
}
