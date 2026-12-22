//! What a commit's lockfile says of a trace's links.

use super::*;
use crate::trace::access::AccessLog;
use crate::trace::builder::{TraceBuilder, TraceExtras};
use crate::trace::format::TraceIdentity;
use crate::trace::link_read::{LinkBase, LinkRead};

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
    let trace = TraceBuilder::new(identity).build_trace(
        &AccessLog::default(),
        Vec::new(),
        &extras,
    );
    assert_eq!(CommitChecker::check_edges(None, &trace).is_ok(), holds);
}
