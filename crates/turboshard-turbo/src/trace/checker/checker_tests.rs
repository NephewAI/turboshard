//! What a commit's lockfile says of a trace's links.

use super::*;
use crate::trace::access::AccessLog;
use crate::trace::builder::{TraceBuilder, TraceExtras};
use crate::trace::format::TraceIdentity;
use crate::trace::link_read::{LinkBase, LinkRead};
use crate::trace::memory_head::MemoryHead;

/// Builds the trace of a task that touched nothing but `links`.
fn build_trace(links: Vec<LinkRead>) -> Trace {
    let identity = TraceIdentity {
        task: "a#b".parse().unwrap(),
        task_hash: None,
        weak_key: None,
        run: turboshard_plan::RunId(1),
        attempt: turboshard_plan::RunAttempt(1),
        shard: "s".into(),
    };
    let extras = TraceExtras {
        links: links.into_iter().collect(),
        ..TraceExtras::default()
    };
    TraceBuilder::new(identity).build_trace(
        &AccessLog::default(),
        Vec::new(),
        &extras,
    )
}

#[rstest::rstest]
#[case::no_links(Vec::new(), true)]
#[case::a_link(
    vec![LinkRead {
        from: LinkBase::Hoisted,
        name: "a".to_owned(),
        answer: None,
    }],
    false
)]
fn without_a_lockfile_only_a_trace_with_no_links_holds(
    #[case] links: Vec<LinkRead>,
    #[case] holds: bool,
) {
    let trace = build_trace(links);
    assert_eq!(CommitChecker::check_edges(None, &trace).is_ok(), holds);
}

#[rstest::rstest]
#[case::the_same(Some(r#"{"name":"root"}"#), true)]
#[case::with_other_dependencies(
    Some(r#"{"name":"root","devDependencies":{"vitest":"5.2.0"}}"#),
    true
)]
#[case::with_another_pnpm(
    Some(r#"{"name":"root","packageManager":"pnpm@12.28.0"}"#),
    false
)]
#[case::that_does_not_parse(Some("{"), false)]
#[case::that_is_gone(None, false)]
fn a_script_runner_reads_the_commits_root_manifest(
    #[case] now: Option<&str>,
    #[case] holds: bool,
) {
    let head =
        now.map(|text| MemoryHead::default().with_file(ROOT_MANIFEST, text));
    let checker = CommitChecker::read_commit(head.as_ref());
    let read = RunnerManifest::parse_manifest(r#"{"name":"root"}"#);
    let trace = Trace {
        runner_manifest: read,
        ..build_trace(Vec::new())
    };
    assert_eq!(checker.check_runner(&trace).is_ok(), holds);
    assert_eq!(checker.check_runner(&build_trace(Vec::new())), Ok(()));
}
