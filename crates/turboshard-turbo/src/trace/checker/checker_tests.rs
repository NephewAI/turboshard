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
        portable_key: None,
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
    assert_eq!(
        CommitChecker::check_edges(None, &WorkspaceLayout::default(), &trace)
            .is_ok(),
        holds
    );
}

#[rstest::rstest]
#[case::while_it_is_the_same("1.0.0", "app", true)]
#[case::until_it_is_another("2.0.0", "app", false)]
#[case::until_a_workspace_package_has_its_name("1.0.0", "A", false)]
fn a_hoisted_choice_holds(
    #[case] version: &str,
    #[case] package: &str,
    #[case] holds: bool,
) {
    let lockfile = format!(
        "importers:
  app: {{dependencies: {{a: {{version: {version}}}}}}}
snapshots:
  a@{version}: {{}}
"
    );
    let edges = LockEdges::parse_edges(&lockfile, |_| None);
    let trace = build_trace(vec![LinkRead {
        from: LinkBase::HoistedChoice,
        name: "a".to_owned(),
        answer: Some("a@1.0.0".to_owned()),
    }]);
    let layout = WorkspaceLayout {
        dirs: [(package.into(), "app".to_owned())].into(),
        ..WorkspaceLayout::default()
    };
    let checked = CommitChecker::check_edges(edges.as_ref(), &layout, &trace);
    assert_eq!(checked.is_ok(), holds);
}

#[rstest::rstest]
#[case::while_it_is_there("lib", "", "lib", "libs/lib", true)]
#[case::until_it_moves("lib", "", "lib", "domains/lib", false)]
#[case::until_it_is_renamed("lib", "", "library", "libs/lib", false)]
#[case::until_the_root_declares_it(
    "lib",
    "lib: {version: link:libs/lib}",
    "lib",
    "libs/lib",
    false
)]
#[case::until_an_instance_has_its_name("a", "", "a", "libs/lib", false)]
fn a_hoisted_workspace_package_holds(
    #[case] name: &str,
    #[case] by_root: &str,
    #[case] package: &str,
    #[case] directory: &str,
    #[case] holds: bool,
) {
    let trace = build_trace(vec![LinkRead::from_package(name, "libs/lib")]);
    let checked = check_workspace(by_root, package, directory, &trace);
    assert_eq!(checked.is_ok(), holds);
}

#[rstest::rstest]
#[case::while_nothing_has_it("lib", "libs/lib", true)]
#[case::while_only_the_root_has_it("absent", "", true)]
#[case::until_a_workspace_package_has_it("absent", "libs/lib", false)]
fn a_hoisted_name_that_was_absent_holds(
    #[case] package: &str,
    #[case] directory: &str,
    #[case] holds: bool,
) {
    let trace = build_trace(vec![LinkRead {
        from: LinkBase::Hoisted,
        name: "absent".to_owned(),
        answer: None,
    }]);
    let checked = check_workspace("", package, directory, &trace);
    assert_eq!(checked.is_ok(), holds);
}

/// Checks the links of `trace` against a commit that has the package `package`
/// in `directory`, one instance of `a`, and a root that declares `by_root`.
fn check_workspace(
    by_root: &str,
    package: &str,
    directory: &str,
    trace: &Trace,
) -> Result<(), TraceMiss> {
    let lockfile = format!(
        "importers:
  .: {{dependencies: {{{by_root}}}}}
  app: {{dependencies: {{a: {{version: 1.0.0}}}}}}
snapshots: {{a@1.0.0: {{}}}}
"
    );
    let edges = LockEdges::parse_edges(&lockfile, |_| None);
    let layout = WorkspaceLayout {
        dirs: [(package.into(), directory.to_owned())].into(),
        ..WorkspaceLayout::default()
    };
    CommitChecker::check_edges(edges.as_ref(), &layout, trace)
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
