//! What a pnpm lockfile installs for a package directory, against a real
//! lockfile and a real repository.

use rstest::rstest;

use super::*;
use crate::trace::memory_head::MemoryHead;
use crate::trace::resolution::PackageVersion;

/// A lockfile whose two importers share nothing; `ODD` is the version of
/// `is-odd` that `libs/ui` installs.
const LOCKFILE: &str = r"lockfileVersion: '9.0'
importers:
  .: {}
  apps/web:
    dependencies:
      left-pad:
        specifier: ^1.3.0
        version: 1.3.0
  libs/ui:
    dependencies:
      is-odd:
        specifier: ^3.0.0
        version: ODD
packages:
  left-pad@1.3.0:
    resolution: {integrity: sha512-aaa}
  is-odd@3.0.1:
    resolution: {integrity: sha512-bbb}
  is-odd@3.0.2:
    resolution: {integrity: sha512-ccc}
  is-number@6.0.0:
    resolution: {integrity: sha512-ddd}
snapshots:
  left-pad@1.3.0: {}
  is-odd@3.0.1:
    dependencies:
      is-number: 6.0.0
  is-odd@3.0.2:
    dependencies:
      is-number: 6.0.0
  is-number@6.0.0: {}
";

/// Writes the lockfile with `is-odd` at `odd`.
fn write_lockfile(odd: &str) -> String {
    LOCKFILE.replace("ODD", odd)
}

/// A head with the two packages' manifests, and a third that only links.
fn build_head() -> MemoryHead {
    MemoryHead::default()
        .with_file(
            "apps/web/package.json",
            concat!(
                r#"{"name":"web","dependencies":{"left-pad":"^1.3.0","#,
                r#""@org/ui":"workspace:*"}}"#,
            ),
        )
        .with_file(
            "libs/ui/package.json",
            r#"{"name":"@org/ui","dependencies":{"is-odd":"^3.0.0"}}"#,
        )
}

/// Builds the resolution of a package version.
fn resolve(name: &str, version: &str) -> PackageResolution {
    PackageResolution {
        name: name.to_owned(),
        version: PackageVersion(version.to_owned()),
    }
}

#[rstest]
#[case::one_package_alone(&["apps/web"], &[("left-pad", "1.3.0")])]
#[case::a_package_and_what_it_pulls_in(
    &["libs/ui"],
    &[("is-odd", "3.0.1"), ("is-number", "6.0.0")],
)]
#[case::a_task_and_the_package_it_depends_on(
    &["apps/web", "libs/ui"],
    &[("left-pad", "1.3.0"), ("is-odd", "3.0.1"), ("is-number", "6.0.0")],
)]
#[case::a_directory_without_a_manifest(&["libs/none"], &[])]
fn a_directory_installs_what_its_manifest_asks_for(
    #[case] directories: &[&str],
    #[case] wanted: &[(&str, &str)],
) {
    let closures =
        LockClosures::parse_lockfile(&write_lockfile("3.0.1")).unwrap();
    let found = closures.find_installed(&build_head(), directories);
    let wanted: BTreeSet<_> =
        wanted.iter().map(|(n, v)| resolve(n, v)).collect();
    assert_eq!(found, wanted);
}

#[rstest]
#[case::the_package_that_is_bumped(&["libs/ui"], false)]
#[case::the_package_that_is_not(&["apps/web"], true)]
fn a_lockfile_bump_changes_only_the_packages_that_use_it(
    #[case] directories: &[&str],
    #[case] unchanged: bool,
) {
    let head = build_head();
    let read = |odd: &str| {
        LockClosures::parse_lockfile(&write_lockfile(odd))
            .unwrap()
            .find_installed(&head, directories)
    };
    assert_eq!(read("3.0.1") == read("3.0.2"), unchanged);
}

#[rstest]
#[case::the_current_form("/react@18.2.0(x@1.0.0)", Some(("react", "18.2.0")))]
#[case::a_scoped_package(
    "@types/node@20.1.0",
    Some(("@types/node", "20.1.0")),
)]
#[case::the_older_form(
    "/react-dom/18.2.0_react@18.2.0",
    Some(("react-dom", "18.2.0")),
)]
#[case::nothing_to_read("", None)]
fn a_lockfile_key_reads_as_a_name_and_a_version(
    #[case] key: &str,
    #[case] wanted: Option<(&str, &str)>,
) {
    let package = Package {
        key: key.to_owned(),
        version: String::new(),
    };
    assert_eq!(
        PackageResolution::from_lock_key(&package.key),
        wanted.map(|(n, v)| resolve(n, v))
    );
}

#[test]
fn text_that_is_not_a_lockfile_is_refused() {
    assert!(LockClosures::parse_lockfile(": : :\n\t-").is_err());
}

const PATCH: &str =
    "2b20eebfc134151307ca149778aec81315c2d3398277ac97e7c53c41db9c8836";
const EDITED: &str =
    "1e74a57a020294cf11b04f0f96d5992a436893dcb9c8e98f9cb45a1a4905fc27";

#[rstest]
#[case::the_same_patch(PATCH, PATCH, true)]
#[case::an_edited_patch(PATCH, EDITED, false)]
#[case::a_store_name_cut_short(PATCH, "2b20eebfc134151307ca149778aec813", true)]
fn a_patched_package_is_installed_only_with_its_patch(
    #[case] on_disk: &str,
    #[case] locked: &str,
    #[case] holds: bool,
) {
    let spelled = format!("3.0.1(patch_hash={locked})");
    let closures =
        LockClosures::parse_lockfile(&write_lockfile(&spelled).replace(
            "  is-odd@3.0.1:\n    dependencies:",
            &format!("  is-odd@{spelled}:\n    dependencies:"),
        ))
        .unwrap();
    let store = format!("is-odd@3.0.1_patch_hash={on_disk}_react@18.2.0");
    let read = [".pnpm", &store, "node_modules", "is-odd", "index.js"];
    let resolution = PackageResolution::read_below_modules(&read).unwrap();
    let found = closures.find_installed(&build_head(), &["libs/ui"]);
    assert_eq!(found.contains(&resolution), holds, "{found:?}");
}
