//! This module checks the metadata file of an action, valid or not.

use rstest::rstest;

use crate::InvalidSetupError;
use crate::runner::dir::ActionDir;

const VALID: &[u8] = b"name: x\nruns:\n  using: node24\n  main: x.js\n";

#[rstest]
#[case::unreadable_yml("action.yml", b"\xff\xfe", Some("couldn't read"))]
#[case::unreadable_yaml("action.yaml", b"\xff\xfe", Some("couldn't read"))]
#[case::not_yaml_yml("action.yml", b"runs: [", Some("isn't a valid action"))]
#[case::not_yaml_yaml("action.yaml", b"runs: [", Some("isn't a valid action"))]
#[case::not_an_action(
    "action.yml",
    b"- a\n- b\n",
    Some("isn't a valid action")
)]
#[case::empty_file("action.yml", b"", Some("isn't a valid action"))]
#[case::valid_yml("action.yml", VALID, None)]
#[case::valid_yaml("action.yaml", VALID, None)]
fn an_actions_metadata_is_unreadable_invalid_or_read(
    #[case] name: &str,
    #[case] bytes: &[u8],
    #[case] failure: Option<&str>,
) {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join(name);
    std::fs::write(&file, bytes).unwrap();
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
