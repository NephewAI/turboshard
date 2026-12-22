//! What a lockfile answers for a link.

use rstest::rstest;

use super::*;

const LOCKFILE: &str = "---
lockfileVersion: '9.0'
importers:
  .: {}
---
lockfileVersion: '9.0'
importers:
  .:
    devDependencies:
      tool: {specifier: ^1, version: 1.0.0}
  apps/web:
    dependencies:
      '@s/a': {specifier: ^1, version: 1.0.0(b@2.0.0)}
    optionalDependencies:
      native: {specifier: ^1, version: 1.0.0}
snapshots:
  '@s/a@1.0.0(b@2.0.0)':
    dependencies:
      b: 2.0.0
  b@2.0.0: {}
  b@3.0.0(x@1.0.0): {}
  tool@1.0.0: {}
";

#[rstest]
#[case::a_declared_dependency(
    LinkBase::Importer("apps/web".to_owned()),
    "@s/a",
    Some("@s/a=1.0.0(b@2.0.0)")
)]
#[case::an_undeclared_name(
    LinkBase::Importer("apps/web".to_owned()), "b", None
)]
#[case::a_scope(
    LinkBase::Importer("apps/web".to_owned()),
    "@s/*",
    Some("@s/a=1.0.0(b@2.0.0)")
)]
#[case::an_instances_dependency(
    LinkBase::Snapshot("@s/a@1.0.0(b@2.0.0)".to_owned()),
    "b",
    Some("b=2.0.0")
)]
#[case::an_undeclared_name_at_the_root(
    LinkBase::Importer(String::new()),
    "b",
    Some("b@2.0.0 b@3.0.0(x@1.0.0)")
)]
#[case::a_name_no_instance_has(LinkBase::Hoisted, "none", None)]
fn a_link_is_answered_from_what_is_declared(
    #[case] from: LinkBase,
    #[case] name: &str,
    #[case] wanted: Option<&str>,
) {
    let edges = LockEdges::parse_edges(LOCKFILE).unwrap();
    let answer = edges.answer_lookup(&from, name);
    assert_eq!(answer.as_deref(), wanted);
}

#[test]
fn text_that_is_no_lockfile_answers_nothing() {
    assert!(LockEdges::parse_edges("just: text\n").is_none());
}
