//! Which link a path below `node_modules` asks for.

use rstest::rstest;

use super::*;

/// A lookup of `name` in `base`.
fn look(base: LookupBase, name: &str) -> LinkLookup {
    LinkLookup {
        base,
        name: name.to_owned(),
    }
}

/// The root's own base.
fn root() -> LookupBase {
    LookupBase::Importer(String::new())
}

#[rstest]
#[case::the_directory(&[], Some(look(root(), "*")))]
#[case::a_scope(&["@s"], Some(look(root(), "@s/*")))]
#[case::a_scoped_name(&["@s", "a", "x.js"], Some(look(root(), "@s/a")))]
#[case::a_tools_entry(&[".bin", "tsc"], None)]
#[case::the_store(&[".pnpm"], Some(look(LookupBase::Hoisted, "*")))]
#[case::the_hoisted_links(
    &[".pnpm", "node_modules", "a"], Some(look(LookupBase::Hoisted, "a"))
)]
#[case::beside_a_package(
    &[".pnpm", "b@1", "node_modules", "a"],
    Some(look(LookupBase::Store("b@1".to_owned()), "a"))
)]
#[case::a_store_entry(&[".pnpm", "b@1"], None)]
fn a_path_asks_for_one_link(
    #[case] below: &[&str],
    #[case] wanted: Option<LinkLookup>,
) {
    assert_eq!(LinkLookup::read_below_modules(&[], below), wanted);
}
