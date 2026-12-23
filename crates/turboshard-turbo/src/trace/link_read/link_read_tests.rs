//! Which installed packages a recorded link leads to.

use super::*;
use crate::trace::resolution::PackageVersion;

#[rstest::rstest]
#[case::declared(LinkBase::Importer("app".into()), "a=1.0.0", true)]
#[case::declared_with_peers(
    LinkBase::Snapshot("b@1.0.0".into()),
    "a=1.0.0(c@2.0.0(d@1.0.0))",
    true
)]
#[case::among_all_that_is_declared(
    LinkBase::Importer("app".into()),
    "@x/b=3.0.0 a=1.0.0",
    true
)]
#[case::declared_under_another_name(
    LinkBase::Importer("app".into()),
    "b=a@1.0.0(c@2.0.0)",
    true
)]
#[case::hoisted_by_choice(LinkBase::HoistedChoice, "a@1.0.0(c@2.0.0)", true)]
#[case::whatever_the_lockfile_installs(LinkBase::WholeLockfile, "f00d", true)]
#[case::another_version(LinkBase::Importer("app".into()), "a=1.0.1", false)]
#[case::another_choice(LinkBase::HoistedChoice, "a@1.0.1", false)]
#[case::another_name(LinkBase::Importer("app".into()), "b=1.0.0", false)]
#[case::another_package_under_its_name(
    LinkBase::Importer("app".into()),
    "a=b@1.0.0",
    false
)]
#[case::only_a_peer_of_the_link(
    LinkBase::Importer("app".into()),
    "b=2.0.0(a@1.0.0)",
    false
)]
#[case::a_patched_one(
    LinkBase::Importer("app".into()),
    "a=1.0.0(patch_hash=0123456789abcdef0)",
    false
)]
#[case::one_of_several_instances(LinkBase::Hoisted, "a@1.0.0 a@2.0.0", false)]
#[case::a_patched_instance_of_several(
    LinkBase::Hoisted,
    "a@1.0.0(patch_hash=ab) a@2.0.0",
    false
)]
#[case::a_workspace_package(LinkBase::HoistedChoice, "link:libs/a", false)]
fn a_link_leads_to_the_version_it_names(
    #[case] from: LinkBase,
    #[case] answer: &str,
    #[case] leads: bool,
) {
    let link = LinkRead {
        from,
        name: "a".to_owned(),
        answer: Some(answer.to_owned()),
    };
    let package = PackageResolution {
        name: "a".to_owned(),
        version: PackageVersion("1.0.0".to_owned()),
    };
    assert_eq!(link.leads_to(&package), leads);
    let absent = LinkRead {
        answer: None,
        ..link
    };
    assert!(!absent.leads_to(&package));
}
