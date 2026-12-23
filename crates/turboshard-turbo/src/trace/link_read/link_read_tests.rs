//! Which installed instances a recorded link leads to.

use super::*;

/// The directory of links of the package in `app`.
fn app_base() -> LinkBase {
    LinkBase::Importer("app".to_owned())
}

#[rstest::rstest]
#[case::declared(app_base(), "a=1.0.0", &["a@1.0.0"])]
#[case::declared_with_peers(
    LinkBase::Snapshot("b@1.0.0".to_owned()),
    "a=1.0.0(c@2.0.0(d@1.0.0))",
    &["a@1.0.0(c@2.0.0(d@1.0.0))"]
)]
#[case::all_that_is_declared(
    app_base(),
    "@x/b=3.0.0 a=1.0.0",
    &["@x/b@3.0.0", "a@1.0.0"]
)]
#[case::declared_under_another_name(
    app_base(),
    "b=a@1.0.0(c@2.0.0)",
    &["a@1.0.0(c@2.0.0)"]
)]
#[case::a_patched_one(
    app_base(),
    "a=1.0.0(patch_hash=0123)",
    &["a@1.0.0(patch_hash=0123)"]
)]
#[case::hoisted_by_choice(
    LinkBase::HoistedChoice,
    "a@1.0.0(c@2.0.0)",
    &["a@1.0.0(c@2.0.0)"]
)]
#[case::the_whole_lockfile(LinkBase::WholeLockfile, "f00d", &[])]
#[case::one_of_several(LinkBase::Hoisted, "a@1.0.0 a@2.0.0", &[])]
#[case::one_of_several_patched(
    LinkBase::Hoisted,
    "a@1.0.0(patch_hash=ab) a@2.0.0",
    &[]
)]
fn a_link_leads_to_the_instances_it_names(
    #[case] from: LinkBase,
    #[case] answer: &str,
    #[case] targets: &[&str],
) {
    let link = LinkRead {
        from,
        name: "a".to_owned(),
        answer: Some(answer.to_owned()),
    };
    assert_eq!(link.list_targets(), targets);
    let answer = None;
    let absent = LinkRead { answer, ..link };
    assert_eq!(absent.list_targets(), Vec::<String>::new());
}

#[rstest::rstest]
#[case::beside("app", "../lib", "lib")]
#[case::below("libs/ui", "./parts", "libs/ui/parts")]
#[case::from_the_root("", "libs/ui", "libs/ui")]
#[case::to_the_root("libs/ui", "../..", "")]
fn a_link_into_the_workspace_leads_to_a_directory(
    #[case] from: &str,
    #[case] path: &str,
    #[case] wanted: &str,
) {
    let base = LinkBase::Importer(from.to_owned());
    assert_eq!(base.resolve_link(path).0, wanted);
}
