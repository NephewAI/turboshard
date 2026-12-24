//! A package reads the same from its key in the lockfile and from pnpm's store.

use rstest::rstest;

use super::*;

#[rstest]
#[case::alone("react@18.2.0", "react@18.2.0", &["react"], "18.2.0")]
#[case::with_a_peer(
    "react-dom@18.2.0(react@18.2.0)",
    "react-dom@18.2.0_react@18.2.0",
    &["react-dom"],
    "18.2.0"
)]
#[case::in_a_scope(
    "@types/7zip@1.0.0",
    "@types+7zip@1.0.0",
    &["@types", "7zip"],
    "1.0.0"
)]
#[case::patched(
    "a@1.0.0(patch_hash=0123456789abcdef0123)(b@2.0.0)",
    "a@1.0.0_patch_hash=0123456789abcdef0123_b@2.0.0",
    &["a"],
    "1.0.0_patch_hash=0123456789abcdef"
)]
fn a_package_reads_the_same_from_the_lockfile_and_the_store(
    #[case] key: &str,
    #[case] store: &str,
    #[case] folders: &[&str],
    #[case] version: &str,
) {
    let locked = PackageResolution::from_lock_key(key).unwrap();
    assert_eq!(locked.name, folders.join("/"));
    assert_eq!(locked.version.0, version);
    let below = [&[PNPM_STORE, store, MODULES_DIRECTORY], folders].concat();
    assert_eq!(PackageResolution::read_below_modules(&below), Some(locked));
}

#[rstest]
#[case::a_version("1.0.0")]
#[case::a_version_with_a_peer("1.0.0(vue@3.5.0)")]
#[case::a_name("react@")]
#[case::an_archive("https://codeload.github.com/some/tool/tar.gz/1f2e3d")]
fn text_without_a_name_and_a_version_is_no_key(#[case] text: &str) {
    assert_eq!(PackageResolution::from_lock_key(text), None);
}
