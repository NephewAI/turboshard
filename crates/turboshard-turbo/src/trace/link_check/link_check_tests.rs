//! How a recorded look is checked against the installed lockfile.

use std::collections::BTreeMap;

use rstest::rstest;

use super::super::blob::BlobId;
use super::super::installed_lock::MODULES_STATE;
use super::super::lookup::{EVERY_NAME, LookupBase};
use super::super::reads::LOCKFILE;
use super::super::recorded_links::RecordedLinks;
use super::*;

const LOCKFILE_TEXT: &str = "lockfileVersion: '9.0'
importers:
  .: {}
  lib: {}
  app:
    dependencies:
      local: {specifier: workspace:*, version: link:../lib}
      renamed: {specifier: npm:a@1, version: a@1.0.0}
      a: {specifier: ^1.0.0, version: 1.0.0}
snapshots:
  a@1.0.0: {}
";
/// Where the lockfile installs its one package.
const INSTALLED: &str = "node_modules/.pnpm/a@1.0.0/node_modules/a";
/// Where an older lockfile installed it.
const OLDER: &str = "node_modules/.pnpm/a@0.9.0/node_modules/a";

#[rstest]
#[case::a_workspace_link("local", Some("lib"), true)]
#[case::a_workspace_link_that_leads_elsewhere("local", Some(INSTALLED), false)]
#[case::a_package("a", Some(INSTALLED), true)]
#[case::a_package_of_an_older_install("a", Some(OLDER), false)]
#[case::an_alias("renamed", Some(INSTALLED), true)]
#[case::an_alias_of_an_older_install("renamed", Some(OLDER), false)]
#[case::an_undeclared_link("stray", Some(INSTALLED), false)]
#[case::an_absent_name("stray", None, true)]
fn a_link_must_be_what_the_lockfile_declares(
    #[case] name: &str,
    #[case] target: Option<&str>,
    #[case] answered: bool,
) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::write(root.join(LOCKFILE), LOCKFILE_TEXT).unwrap();
    std::fs::create_dir_all(root.join("node_modules")).unwrap();
    let state = "{\"virtualStoreDirMaxLength\": 60}";
    std::fs::write(root.join(MODULES_STATE), state).unwrap();
    let modules = root.join("app/node_modules");
    std::fs::create_dir_all(&modules).unwrap();
    if let Some(target) = target.map(|target| root.join(target)) {
        std::fs::create_dir_all(&target).unwrap();
        std::os::unix::fs::symlink(target, modules.join(name)).unwrap();
    }
    let lock = InstalledLock::read_installed(root).unwrap();
    assert_eq!(lock.longest, 60);
    let lookup = LinkLookup {
        base: LookupBase::Importer("app".to_owned()),
        name: name.to_owned(),
    };
    let found = lock.record_lookup(root, &lookup, false);
    assert_eq!(found.is_ok(), answered);
}

#[test]
fn no_look_is_answered_without_a_lockfile() {
    let lookup = LinkLookup {
        base: LookupBase::Importer("app".to_owned()),
        name: "a".to_owned(),
    };
    let looks = BTreeMap::from([(lookup, false)]);
    let recorded = RecordedLinks::record_links(None, Path::new("/"), &looks);
    assert!(recorded.links.is_empty());
    assert_eq!(recorded.unanswered, ["app/node_modules/a"]);
}

#[test]
fn a_hoisted_name_that_is_absent_is_answered() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join(LOCKFILE), LOCKFILE_TEXT).unwrap();
    let lock = InstalledLock::read_installed(dir.path()).unwrap();
    let lookup = LinkLookup {
        base: LookupBase::Hoisted,
        name: "a".to_owned(),
    };
    let found = lock.record_lookup(dir.path(), &lookup, false);
    let link = found.ok().flatten().unwrap();
    assert_eq!(link.answer.as_deref(), Some("a@1.0.0"));
}

#[rstest]
#[case::an_undeclared_workspace_package_of_the_root(
    LookupBase::Importer(String::new()),
    "lib",
    "lib",
    true
)]
#[case::an_undeclared_link_of_the_root(
    LookupBase::Importer(String::new()),
    "a",
    INSTALLED,
    true
)]
#[case::the_hoisted_directory(LookupBase::Hoisted, EVERY_NAME, INSTALLED, true)]
#[case::a_package_of_an_older_install(LookupBase::Hoisted, "a", OLDER, false)]
fn a_link_that_pnpm_chose_depends_on_the_whole_lockfile(
    #[case] base: LookupBase,
    #[case] name: &str,
    #[case] target: &str,
    #[case] answered: bool,
) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    std::fs::write(root.join(LOCKFILE), LOCKFILE_TEXT).unwrap();
    let name = name.to_owned();
    let lookup = LinkLookup { base, name };
    std::fs::create_dir_all(root.join(target)).unwrap();
    let link = root.join(lookup.to_link_path());
    std::fs::create_dir_all(link.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(root.join(target), link).unwrap();
    let lock = InstalledLock::read_installed(&root).unwrap();
    let found = lock.record_lookup(&root, &lookup, true).ok().flatten();
    let whole = LinkRead {
        from: LinkBase::WholeLockfile,
        name: EVERY_NAME.to_owned(),
        answer: Some(BlobId::hash_bytes(LOCKFILE_TEXT.as_bytes()).to_string()),
    };
    assert_eq!(found, answered.then_some(whole));
}

/// Links `target` as each hoisted name in the install at `root`.
fn hoist_links(root: &Path, links: &[(&str, &str)]) {
    for (name, target) in links {
        let link = root.join("node_modules/.pnpm/node_modules").join(name);
        std::fs::create_dir_all(root.join(target)).unwrap();
        std::fs::create_dir_all(link.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(root.join(target), link).unwrap();
    }
}

#[rstest]
#[case::by_its_rule(&[("a", INSTALLED)], "", LinkBase::HoistedChoice)]
#[case::while_another_link_breaks_the_rule(
    &[("a", INSTALLED), ("renamed", OLDER)],
    "",
    LinkBase::WholeLockfile
)]
#[case::with_directory_names_of_another_length(
    &[("a", INSTALLED)],
    "{\"virtualStoreDirMaxLength\": 60}",
    LinkBase::WholeLockfile
)]
fn a_hoisted_package_depends_on_what_pnpm_picked(
    #[case] links: &[(&str, &str)],
    #[case] state: &str,
    #[case] wanted: LinkBase,
) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    std::fs::write(root.join(LOCKFILE), LOCKFILE_TEXT).unwrap();
    hoist_links(&root, links);
    std::fs::write(root.join(MODULES_STATE), state).unwrap();
    let lock = InstalledLock::read_installed(&root).unwrap();
    let lookup = LinkLookup {
        base: LookupBase::Hoisted,
        name: "a".to_owned(),
    };
    let found = lock.record_lookup(&root, &lookup, false).ok().flatten();
    let link = found.unwrap();
    let is_ruled = wanted == LinkBase::HoistedChoice;
    assert_eq!(link.answer.as_deref() == Some("a@1.0.0"), is_ruled);
    assert_eq!(link.from, wanted);
}

#[rstest]
#[case::as_its_own_name("lib", Some("link:lib"))]
#[case::as_the_name_of_an_instance("a", None)]
fn a_hoisted_workspace_package_depends_on_its_directory(
    #[case] name: &str,
    #[case] answer: Option<&str>,
) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    std::fs::write(root.join(LOCKFILE), LOCKFILE_TEXT).unwrap();
    hoist_links(&root, &[(name, "lib")]);
    let lock = InstalledLock::read_installed(&root).unwrap();
    let lookup = LinkLookup {
        base: LookupBase::Hoisted,
        name: name.to_owned(),
    };
    let found = lock.record_lookup(&root, &lookup, false).ok().flatten();
    let link = found.unwrap();
    let is_named = link.from == LinkBase::HoistedChoice;
    assert_eq!(link.answer.as_deref().filter(|_| is_named), answer);
}

#[test]
fn a_listing_of_a_package_depends_on_what_the_package_declares() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join(LOCKFILE), LOCKFILE_TEXT).unwrap();
    let lock = InstalledLock::read_installed(dir.path()).unwrap();
    let lookup = LinkLookup {
        base: LookupBase::Importer("app".to_owned()),
        name: EVERY_NAME.to_owned(),
    };
    let found = lock.record_lookup(dir.path(), &lookup, true).ok().flatten();
    let from = LinkBase::Importer("app".to_owned());
    assert_eq!(found.map(|link| link.from), Some(from));
}

#[test]
fn many_links_that_pnpm_chose_are_recorded_once() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    std::fs::write(root.join(LOCKFILE), LOCKFILE_TEXT).unwrap();
    let looks: BTreeMap<LinkLookup, bool> = [("app", "app"), ("lib", "lib")]
        .map(|(name, target)| {
            let base = LookupBase::Importer(String::new());
            let name = name.to_owned();
            let lookup = LinkLookup { base, name };
            std::fs::create_dir_all(root.join(target)).unwrap();
            let link = root.join(lookup.to_link_path());
            std::fs::create_dir_all(link.parent().unwrap()).unwrap();
            std::os::unix::fs::symlink(root.join(target), link).unwrap();
            (lookup, false)
        })
        .into();
    let lock = InstalledLock::read_installed(&root).unwrap();
    let found = RecordedLinks::record_links(Some(&lock), &root, &looks);
    assert_eq!(found.unanswered, Vec::<String>::new());
    assert_eq!(found.links.len(), 1);
}
