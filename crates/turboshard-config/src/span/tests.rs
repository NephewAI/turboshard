use bolero::{check, one_value_of};

use super::SpanIndex;
use crate::tests::support::CaseError;
use crate::{RawConfig, SourceText};

#[test]
fn every_key_path_starts_at_its_own_key() {
    check!().with_type::<RawConfig>().for_each(|raw| {
        let source = SourceText::from(serde_yaml_ng::to_string(raw)?);
        let spans = SpanIndex::from_yaml(&String::from("c.yml"), &source)?;
        spans.span_paths().for_each(|(path, span)| {
            let key = source
                .slice_from_offset(span.key)
                .trim_start_matches(['\'', '"']);
            let named = path.last_key().map_or("", AsRef::as_ref);
            if span.key != span.value {
                assert!(
                    key.starts_with(named),
                    "{path} in\n{}",
                    source.as_ref()
                );
            }
        });
        Ok::<(), CaseError>(())
    });
}

#[test]
fn a_path_starts_inside_its_parent() {
    check!().with_type::<RawConfig>().for_each(|raw| {
        let source = SourceText::from(serde_yaml_ng::to_string(raw)?);
        let spans = SpanIndex::from_yaml(&String::from("c.yml"), &source)?;
        spans.span_paths().for_each(|(path, span)| {
            let parent =
                path.walk_up().nth(1).and_then(|p| spans.find_span(&p));
            if let Some(parent) = parent {
                assert!(parent.value <= span.key, "{path}");
            }
        });
        Ok::<(), CaseError>(())
    });
}

#[test]
fn a_value_starts_at_its_own_text_in_flow_or_block_style() {
    let snippets = one_value_of([
        ("a: &x 1\nb: *x\n", "b", "*x"),
        ("items:\n  - k: 1\n  - [2, 3]\n", "items.0", "k: 1"),
        ("items:\n  - k: 1\n  - [2, 3]\n", "items.1", "[2, 3]"),
        ("key: {a: 1}\nnext: 1\n", "key", "{a: 1}"),
        ("key:\n  - 2\nnext: 1\n", "key", "- 2"),
        ("key: 4\nnext: 1\n", "key", "4"),
    ]);
    check!().with_generator(snippets).exhaustive().for_each(
        |(text, at, starts)| {
            let source = SourceText::from((*text).to_owned());
            let spans = SpanIndex::from_yaml(&String::from("c.yml"), &source)?;
            let span = spans
                .span_paths()
                .find(|(path, _)| path.to_string() == *at)
                .map(|(_, span)| span)
                .ok_or(CaseError::Missing)?;
            assert!(source.slice_from_offset(span.value).starts_with(starts));
            Ok::<(), CaseError>(())
        },
    );
}

#[test]
fn a_scan_error_is_reported_at_its_one_based_line_and_column() {
    check!()
        .with_generator((0..4usize, 1..6usize))
        .exhaustive()
        .for_each(|(lines, pad)| {
            let text =
                format!("{}k:{}@\n", "a: 1\n".repeat(*lines), " ".repeat(*pad));
            let source = SourceText::from(text);
            let error = SpanIndex::from_yaml(&String::from("c.yml"), &source)
                .err()
                .ok_or(CaseError::Missing)?;
            let at = error.source_place().ok_or(CaseError::Missing)?;
            let found = (
                usize::try_from(at.line.0).ok(),
                usize::try_from(at.column.0).ok(),
            );
            assert_eq!(found, (lines.checked_add(1), pad.checked_add(3)));
            Ok::<(), CaseError>(())
        });
}
