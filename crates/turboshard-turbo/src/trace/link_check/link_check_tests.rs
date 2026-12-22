//! How a recorded look is checked against the installed lockfile.

use rstest::rstest;

use super::*;

const LOCKFILE_TEXT: &str = "lockfileVersion: '9.0'
importers:
  .: {}
  app:
    dependencies:
      local: {specifier: workspace:*, version: link:../lib}
      renamed: {specifier: npm:a@1, version: a@1.0.0}
snapshots:
  a@1.0.0: {}
";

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
