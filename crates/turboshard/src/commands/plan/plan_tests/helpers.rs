//! The helpers that the tests of this module share.

pub(crate) mod plan_workspaces;

use serde_json::Value;
use turboshard_plan::{
    RunAttempt, RunId, ShardName, TaskHash, TaskHashParts, TaskKey,
};
use turboshard_turbo::{
    BlobId, FileRead, PathIndex, TaskBasis, Trace, TraceIdentity, TraceVersion,
    WeakKey,
};

use self::plan_workspaces::PlanCase;

/// The run whose traces the scenarios store.
pub(crate) const RECORDED: u64 = 4001;

/// The file that every recorded trace read.
pub(crate) const READ_FILE: &str = "packages/p0/src/index.txt";

/// Builds the trace that run `RECORDED` made of the task `task`, which read
/// `READ_FILE` as the checkout holds it now.
pub(crate) fn record_trace(case: &PlanCase, task: &Value) -> Trace {
    let text = std::fs::read_to_string(case.checkout_root().join(READ_FILE))
        .expect("read the source");
    let blob: BlobId =
        serde_json::from_value(Value::String(hash_blob(&text))).expect("blob");
    let first_path: PathIndex = serde_json::from_value(0.into()).unwrap();
    let parts: TaskHashParts =
        serde_json::from_value(task["parts"].clone()).expect("parts");
    let basis = TaskBasis::from_parts(&parts);
    let id = task["id"].as_str().expect("an id");
    let hash = task["hash"].as_str().expect("a hash");
    Trace {
        version: TraceVersion::Four,
        identity: TraceIdentity {
            task: id.parse::<TaskKey>().expect("a task key"),
            task_hash: Some(TaskHash::from(hash)),
            weak_key: Some(WeakKey::derive_weak_key(&basis)),
            portable_key: None,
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
