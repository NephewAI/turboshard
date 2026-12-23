//! Which link a path below `node_modules` asks for.

use rstest::rstest;

use super::*;

/// A lookup of `name` in `base`.
fn ask_link(base: LookupBase, name: &str) -> LinkLookup {
    LinkLookup {
        base,
        name: name.to_owned(),
    }
}

/// The root's own base.
fn root_base() -> LookupBase {
    LookupBase::Importer(String::new())
}

#[rstest]
#[case::the_directory(&[], Some(ask_link(root_base(), "*")))]
#[case::a_scope(&["@s"], Some(ask_link(root_base(), "@s/*")))]
#[case::a_scoped_name(
    &["@s", "a", "x.js"],
    Some(ask_link(root_base(), "@s/a"))
)]
#[case::a_program(&[".bin", "tsc"], Some(ask_link(root_base(), ".bin")))]
#[case::a_tools_entry(&[".cache", "tsc"], None)]
#[case::the_store(&[".pnpm"], Some(ask_link(LookupBase::Hoisted, "*")))]
#[case::the_hoisted_links(
    &[".pnpm", "node_modules", "a"], Some(ask_link(LookupBase::Hoisted, "a"))
)]
#[case::beside_a_package(
    &[".pnpm", "b@1", "node_modules", "a"],
    Some(ask_link(LookupBase::Store("b@1".to_owned()), "a"))
)]
#[case::a_store_entry(&[".pnpm", "b@1"], None)]
fn a_path_asks_for_one_link(
    #[case] below: &[&str],
    #[case] wanted: Option<LinkLookup>,
) {
    assert_eq!(LinkLookup::read_below_modules(&[], below), wanted);
}
