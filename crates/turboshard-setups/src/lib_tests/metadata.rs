//! This module checks the metadata file of an action, valid or not.

use std::os::unix::fs::PermissionsExt;

use rstest::rstest;

use crate::InvalidSetupError;
use crate::runner::dir::ActionDir;

const VALID: &[u8] = b"name: x\nruns:\n  using: node24\n  main: x.js\n";
const MARKED: &[u8] =
    b"\xEF\xBB\xBFname: x\nruns:\n  using: node24\n  main: x.js\n";
const LOOSE: &[u8] = b"# \xff\nname: x\nruns:\n  using: node24\n  main: x.js\n";

#[rstest]
#[case::unreadable_yml("action.yml", VALID, 0o000, Some("couldn't read"))]
#[case::unreadable_yaml("action.yaml", VALID, 0o000, Some("couldn't read"))]
#[case::not_yaml_yml(
    "action.yml",
    b"runs: [",
    0o644,
    Some("isn't a valid action")
)]
#[case::not_yaml_yaml(
    "action.yaml",
    b"runs: [",
    0o644,
    Some("isn't a valid action")
)]
#[case::not_an_action(
    "action.yml",
    b"- a\n- b\n",
    0o644,
    Some("isn't a valid action")
)]
#[case::empty_file("action.yml", b"", 0o644, Some("isn't a valid action"))]
#[case::valid_yml("action.yml", VALID, 0o644, None)]
#[case::valid_yaml("action.yaml", VALID, 0o644, None)]
#[case::utf8_mark("action.yml", MARKED, 0o644, None)]
#[case::invalid_bytes_in_a_comment("action.yml", LOOSE, 0o644, None)]
fn an_actions_metadata_is_unreadable_invalid_or_read(
    #[case] name: &str,
    #[case] bytes: &[u8],
    #[case] mode: u32,
    #[case] failure: Option<&str>,
) {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join(name);
    std::fs::write(&file, bytes).unwrap();
    std::fs::set_permissions(&file, PermissionsExt::from_mode(mode)).unwrap();
    let shown = file.display().to_string();
    match (ActionDir::read_action_file(dir.path()), failure) {
        (Ok(found), None) => assert_eq!(found.dir, dir.path()),
        (Err(error), Some(said)) => {
            let text = error.to_string();
            assert!(text.contains(said) && text.contains(&shown), "{text}");
        }
        (read, _) => panic!("unexpected {:?}", read.map(|found| found.dir)),
    }
    let missing = ActionDir::read_action_file(&dir.path().join("none"));
    assert!(matches!(
        missing,
        Err(InvalidSetupError::ActionMissing { .. })
    ));
}
