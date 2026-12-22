//! How a recorded look is checked against the installed lockfile.

use std::collections::BTreeMap;

use rstest::rstest;

use super::super::blob::BlobId;
use super::super::installed_lock::MODULES_STATE;
use super::super::lookup::LookupBase;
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
snapshots:
  a@1.0.0: {}
";
/// Where the lockfile installs its one package.
const INSTALLED: &str = "node_modules/.pnpm/a@1.0.0/node_modules/a";

#[rstest]
#[case::a_workspace_link("app", "local", true, true)]
#[case::an_alias("app", "renamed", true, true)]
#[case::an_undeclared_link("app", "stray", true, false)]
#[case::an_absent_name("app", "stray", false, true)]
fn a_link_must_be_what_the_lockfile_declares(
    #[case] importer: &str,
    #[case] name: &str,
    #[case] present: bool,
    #[case] answered: bool,
) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::write(root.join(LOCKFILE), LOCKFILE_TEXT).unwrap();
    let store = root.join("node_modules/.pnpm/a@1.0.0/node_modules/a");
    std::fs::create_dir_all(&store).unwrap();
    let state = "{\"virtualStoreDirMaxLength\": 60}";
    std::fs::write(root.join(MODULES_STATE), state).unwrap();
    let modules = root.join(importer).join("node_modules");
    std::fs::create_dir_all(&modules).unwrap();
    if present {
        std::os::unix::fs::symlink(&store, modules.join(name)).unwrap();
    }
    let lock = InstalledLock::read_installed(root).unwrap();
    assert_eq!(lock.longest, 60);
    let lookup = LinkLookup {
        base: LookupBase::Importer(importer.to_owned()),
        name: name.to_owned(),
    };
    let found = lock.record_lookup(root, &lookup, false);
    assert_eq!(found.is_ok(), answered);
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
#[case::a_hoisted_package(LookupBase::Hoisted, "a", INSTALLED, true)]
#[case::a_hoisted_workspace_package(LookupBase::Hoisted, "lib", "lib", true)]
#[case::an_undeclared_link_of_the_root(
    LookupBase::Importer(String::new()),
    "a",
    INSTALLED,
    true
)]
#[case::the_hoisted_directory(LookupBase::Hoisted, EVERY_NAME, INSTALLED, true)]
#[case::a_package_of_an_older_install(
    LookupBase::Hoisted,
    "a",
    "node_modules/.pnpm/a@0.9.0/node_modules/a",
    false
)]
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

#[test]
fn many_links_that_pnpm_chose_are_recorded_once() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    std::fs::write(root.join(LOCKFILE), LOCKFILE_TEXT).unwrap();
    let looks: BTreeMap<LinkLookup, bool> = [("a", INSTALLED), ("lib", "lib")]
        .map(|(name, target)| {
            let base = LookupBase::Hoisted;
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
