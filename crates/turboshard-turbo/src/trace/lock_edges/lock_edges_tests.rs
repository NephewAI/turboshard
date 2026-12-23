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
    let edges = LockEdges::parse_edges(LOCKFILE, |_| None).unwrap();
    let answer = edges.answer_lookup(&from, name);
    assert_eq!(answer.as_deref(), wanted);
}

const PROGRAMS_LOCKFILE: &str = "lockfileVersion: '9.0'
importers:
  .:
    dependencies:
      plain: {specifier: ^1, version: 1.0.0}
      tool: {specifier: ^1, version: 1.0.0(p@1.0.0)}
  apps/web:
    dependencies:
      alias: {specifier: npm:tool@1, version: tool@1.0.0(p@2.0.0)}
      lib: {specifier: workspace:*, version: link:../../libs/lib}
      maker: {specifier: workspace:*, version: link:../../libs/maker}
  libs/lib: {}
  libs/maker: {}
packages:
  plain@1.0.0: {}
  tool@1.0.0: {hasBin: true}
snapshots:
  plain@1.0.0: {}
  tool@1.0.0(p@1.0.0): {}
  tool@1.0.0(p@2.0.0): {}
";

/// The manifest of `libs/maker`, which has a program.
const MAKER: &str = r#"{"name":"maker","bin":{"make":"make.mjs"}}"#;

#[rstest]
#[case::the_declared_instance("", &["tool=1.0.0(p@1.0.0)"])]
#[case::an_alias_and_a_workspace_package(
    "apps/web",
    &["alias=tool@1.0.0(p@2.0.0)", "maker=link:../../libs/maker#"]
)]
#[case::none_where_nothing_is_declared("libs/lib", &[])]
#[case::none_outside_the_workspace("libs", &[])]
fn the_programs_are_answered_by_what_declares_them(
    #[case] directory: &str,
    #[case] wanted: &[&str],
) {
    let manifests = [
        ("libs/lib/package.json", r#"{"name":"lib"}"#),
        ("libs/maker/package.json", MAKER),
    ];
    let read = |path: &str| {
        let found = manifests.iter().find(|(at, _)| *at == path);
        found.map(|(_, text)| (*text).to_owned())
    };
    let edges = LockEdges::parse_edges(PROGRAMS_LOCKFILE, read).unwrap();
    let base = LinkBase::Importer(directory.to_owned());
    let answer = edges.answer_lookup(&base, PROGRAMS).unwrap_or_default();
    let answers: Vec<&str> = answer.split_whitespace().collect();
    assert_eq!(answers.len(), wanted.len());
    let pairs = answers.iter().zip(wanted);
    assert!(
        pairs.clone().all(|(got, want)| got.starts_with(want)),
        "{answer}"
    );
}

#[test]
fn text_that_is_no_lockfile_answers_nothing() {
    assert!(LockEdges::parse_edges("just: text\n", |_| None).is_none());
}
