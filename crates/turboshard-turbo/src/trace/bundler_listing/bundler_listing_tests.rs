//! Which listings of a bundler say nothing.

use rstest::rstest;

use super::*;

#[rstest]
#[case::of_the_store_on_the_way_to_a_file("b $/.pnpm", "b $/.pnpm/a@1", true)]
#[case::of_the_store_by_another_program("d $/.pnpm", "b $/.pnpm/a@1", false)]
#[case::of_the_store_and_every_directory_in_it(
    "b $/.pnpm",
    "b $/.pnpm/a@1\nb $/.pnpm/node_modules",
    false
)]
#[case::of_the_store_and_what_another_program_listed(
    "b $/.pnpm",
    "b $/.pnpm/a@1\nd $/.pnpm/node_modules",
    true
)]
#[case::of_the_hoisted_links("b $/.pnpm/node_modules", "", true)]
#[case::of_a_scope_with_only_links("b $/.pnpm/node_modules/@s", "", true)]
#[case::of_the_links_of_a_package("b $/.pnpm/a@1/node_modules", "", false)]
#[case::of_the_links_of_the_root("b $", "", false)]
fn a_listing_says_nothing(
    #[case] listing: &str,
    #[case] others: &str,
    #[case] says_nothing: bool,
) {
    let dir = tempfile::tempdir().unwrap();
    let modules = dir.path().join("node_modules");
    let store = modules.join(".pnpm");
    std::fs::create_dir_all(store.join("a@1/node_modules/a")).unwrap();
    std::fs::create_dir_all(store.join("node_modules/@s")).unwrap();
    let link = store.join("node_modules/@s/a");
    std::os::unix::fs::symlink(store.join("a@1/node_modules/a"), link).unwrap();
    std::fs::write(store.join("lock.yaml"), "").unwrap();
    let modules = modules.to_string_lossy();
    let read_line = |line: &str| line.replace('$', &modules).parse().unwrap();
    let listing: ShimLine = read_line(listing);
    let listings = BundlerListings {
        classifier: &PathClassifier::new(&dir.path().to_string_lossy()),
        lines: &others.lines().map(read_line).collect(),
    };
    assert_eq!(listings.is_passing_look(&listing), says_nothing);
}
