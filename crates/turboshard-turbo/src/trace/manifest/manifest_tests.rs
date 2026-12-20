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
    true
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

/// Builds manifest text whose `exports` maps each `./k<n>` to `./t<n>.js`,
/// and each key of `patterns` to a pattern target.
fn print_exports(
    keys: &[u8],
    target: &str,
    patterns: &[u8],
) -> ManifestFingerprint {
    let table: Map<String, Value> = keys
        .iter()
        .map(|key| {
            (
                format!("./k{key}"),
                Value::from(format!("./{target}{key}.js")),
            )
        })
        .chain(patterns.iter().map(|key| {
            (format!("./p{key}/*"), Value::from(format!("./p{key}/*.js")))
        }))
        .collect();
    print(&serde_json::json!({ "name": "a", "exports": table }).to_string())
}

#[test]
fn added_non_pattern_exports_leave_the_fingerprint_unaffected() {
    check!()
        .with_type::<(Vec<u8>, Vec<u8>)>()
        .for_each(|(kept, added)| {
            let mut all = kept.clone();
            all.extend(added);
            let before = print_exports(kept, "t", &[]);
            assert!(before.is_unaffected_by(&print_exports(&all, "t", &[])));
        });
}

#[test]
fn a_removed_changed_or_pattern_export_affects_the_fingerprint() {
    check!()
        .with_type::<(Vec<u8>, u8)>()
        .for_each(|(keys, extra)| {
            let mut keys = keys.clone();
            keys.sort_unstable();
            keys.dedup();
            let Some((_, rest)) = keys.split_first() else {
                return;
            };
            let before = print_exports(&keys, "t", &[]);
            assert!(!before.is_unaffected_by(&print_exports(rest, "t", &[])));
            assert!(!before.is_unaffected_by(&print_exports(&keys, "u", &[])));
            assert!(!before.is_unaffected_by(&print_exports(
                &keys,
                "t",
                &[*extra]
            )));
        });
}

#[test]
fn added_non_pattern_imports_leave_the_fingerprint_unaffected() {
    let before = print(r##"{"imports":{"#a":"./a.js"}}"##);
    let more = print(r##"{"imports":{"#a":"./a.js","#b":"./b.js"}}"##);
    let pattern = print(r##"{"imports":{"#a":"./a.js","#b/*":"./b/*.js"}}"##);
    assert!(before.is_unaffected_by(&more));
    assert!(!before.is_unaffected_by(&pattern));
}

#[test]
fn an_added_exact_export_next_to_a_pattern_export_affects_the_fingerprint() {
    check!().with_type::<(Vec<u8>, u8, u8)>().for_each(
        |(keys, extra, pattern)| {
            if keys.contains(extra) {
                return;
            }
            let mut grown = keys.clone();
            grown.push(*extra);
            let before = print_exports(keys, "t", &[*pattern]);
            let after = print_exports(&grown, "t", &[*pattern]);
            assert!(!before.is_unaffected_by(&after));
        },
    );
}

#[rstest]
#[case::a_json_list("[]")]
#[case::a_json_number("1")]
fn json_that_is_not_an_object_has_no_manifest_fingerprint(#[case] text: &str) {
    assert_eq!(ManifestFingerprint::read_manifest(text), None);
}

#[test]
fn a_workspace_file_that_is_not_a_map_has_no_fingerprint() {
    assert_eq!(ManifestFingerprint::read_workspace("- apps/*\n"), None);
}
