//! Which edits of a `package.json` change its fingerprint.

use bolero::check;
use rstest::rstest;

use super::*;

/// Fingerprints manifest text that must parse.
fn print(text: &str) -> ManifestFingerprint {
    ManifestFingerprint::read_manifest(text).unwrap()
}

#[rstest]
#[case::the_version(
    r#"{"name":"a","version":"1"}"#,
    r#"{"name":"a","version":"2"}"#,
    true
)]
#[case::the_scripts(
    r#"{"name":"a"}"#,
    r#"{"name":"a","scripts":{"t":"x"}}"#,
    true
)]
#[case::a_dependency_version(
    r#"{"dependencies":{"x":"1"}}"#,
    r#"{"dependencies":{"x":"2"}}"#,
    true
)]
#[case::the_dev_dependencies(
    r#"{"name":"a"}"#,
    r#"{"name":"a","devDependencies":{"y":"1"}}"#,
    true
)]
#[case::the_name(r#"{"name":"a"}"#, r#"{"name":"b"}"#, false)]
#[case::the_exports(r#"{"exports":"./a"}"#, r#"{"exports":"./b"}"#, false)]
#[case::the_imports(
    r##"{"imports":{"#a":"./a"}}"##,
    r##"{"imports":{"#a":"./b"}}"##,
    false
)]
#[case::the_main(r#"{"main":"a"}"#, r#"{"main":"b"}"#, false)]
#[case::the_module(r#"{"module":"a"}"#, r#"{"module":"b"}"#, false)]
#[case::the_types(r#"{"types":"a"}"#, r#"{"types":"b"}"#, false)]
#[case::the_type(r#"{"type":"module"}"#, r#"{"type":"commonjs"}"#, false)]
#[case::a_new_dependency(
    r#"{"dependencies":{"x":"1"}}"#,
    r#"{"dependencies":{"x":"1","y":"1"}}"#,
    false
)]
fn an_edit_changes_the_fingerprint_only_when_it_touches_what_matters(
    #[case] before: &str,
    #[case] after: &str,
    #[case] same: bool,
) {
    assert_eq!(print(before) == print(after), same);
}

#[test]
fn text_that_is_not_an_object_has_no_fingerprint() {
    check!().with_type::<String>().for_each(|bytes| {
        let parsed = serde_json::from_str::<Value>(bytes);
        if !matches!(parsed, Ok(Value::Object(_))) {
            assert_eq!(ManifestFingerprint::read_manifest(bytes), None);
        }
    });
}

#[test]
fn the_order_of_dependency_names_does_not_matter() {
    assert_eq!(
        print(r#"{"dependencies":{"a":"1","b":"1"}}"#),
        print(r#"{"dependencies":{"b":"2","a":"1"}}"#)
    );
}
