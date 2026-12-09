//! Tests for listing the tags of a `turbo.json`.

use rstest::rstest;

use super::{TaskTagLiteral, TurboJsonScope};

/// A task, a tag and the text that the tag's span covers.
type Row<'a> = (&'a str, &'a str, &'a str);

/// The owned form of a row.
type OwnedRow = (String, String, String);

/// Lists the tags as task, tag and the text that their span covers.
fn list_with_spans(text: &str, scope: TurboJsonScope) -> Vec<OwnedRow> {
    TaskTagLiteral::list_in_tasks(text, scope)
        .into_iter()
        .map(|literal| {
            let start = literal.at.offset();
            let end = start.saturating_add(literal.at.len());
            let covered = text.get(start..end).expect("a span inside the text");
            (literal.task, literal.tag, covered.to_owned())
        })
        .collect()
}

#[rstest]
#[case::root_tasks(
    TurboJsonScope::Root,
    concat!(
        r#"{ "tasks": { "build": { "tags": ["a", "needs:x"] }, "#,
        r#""test": { "tags": ["b"] } } }"#,
    ),
    &[
        ("build", "a", "\"a\""),
        ("build", "needs:x", "\"needs:x\""),
        ("test", "b", "\"b\""),
    ]
)]
#[case::package_tasks(
    TurboJsonScope::Package,
    concat!(
        r#"{ "extends": ["//"], "#,
        r#""tasks": { "web#build": { "tags": ["pool:big"] } } }"#,
    ),
    &[("web#build", "pool:big", "\"pool:big\"")]
)]
#[case::comments_and_trailing_commas(
    TurboJsonScope::Root,
    "{\n  // note\n  \"tasks\": { \"build\": { \"tags\": [\"a\",], }, },\n}\n",
    &[("build", "a", "\"a\"")]
)]
#[case::escapes_resolve_in_the_tag_not_the_span(
    TurboJsonScope::Root,
    r#"{ "tasks": { "build": { "tags": ["a\u0062"] } } }"#,
    &[("build", "ab", "\"a\\u0062\"")]
)]
#[case::a_description_is_not_a_tag(
    TurboJsonScope::Root,
    r#"{ "tasks": { "build": { "description": "pool:big" } } }"#,
    &[]
)]
#[case::no_tasks(TurboJsonScope::Root, "{}", &[])]
#[case::not_json(TurboJsonScope::Package, "{", &[])]
fn a_turbo_json_lists_the_tags_of_its_tasks(
    #[case] scope: TurboJsonScope,
    #[case] text: &str,
    #[case] expected: &[Row<'_>],
) {
    let expected: Vec<_> = expected
        .iter()
        .map(|(task, tag, covered)| {
            ((*task).to_owned(), (*tag).to_owned(), (*covered).to_owned())
        })
        .collect();
    assert_eq!(list_with_spans(text, scope), expected);
}
