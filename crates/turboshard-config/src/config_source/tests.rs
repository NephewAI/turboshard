use bolero::{check, one_value_of};
use miette::SourceCode as _;

use super::{ConfigSource, KeyPath};
use crate::tests::support::{CaseBudget, CaseCount, CaseError};
use crate::{ConfigError, RawConfig};

/// How many cases the placing property runs.
static PLACING_CASES: CaseBudget = CaseBudget::with_cases(CaseCount::PLENTY);

#[test]
fn every_key_path_starts_at_its_own_key() {
    check!().with_type::<RawConfig>().for_each(|raw| {
        let source = raw.index_case()?;
        source.spans.iter().for_each(|(path, span)| {
            let at = source.key_span_at(path);
            let key = source
                .file_text()
                .get(at.offset()..)
                .unwrap_or_default()
                .trim_start_matches(['\'', '"']);
            let named = path.0.last().map_or("", AsRef::as_ref);
            if span.key != span.value {
                assert!(key.starts_with(named), "{path}");
            }
        });
        Ok::<(), CaseError>(())
    });
}

#[test]
fn a_path_starts_inside_its_parent() {
    check!().with_type::<RawConfig>().for_each(|raw| {
        let source = raw.index_case()?;
        source.spans.keys().for_each(|path| {
            let parent =
                KeyPath(path.0.iter().rev().skip(1).rev().cloned().collect());
            if !path.0.is_empty() {
                let inside = source.key_span_at(path).offset();
                assert!(
                    source.value_span_at(&parent).offset() <= inside,
                    "{path}"
                );
            }
        });
        Ok::<(), CaseError>(())
    });
}

#[test]
fn a_value_is_spanned_by_its_own_text_in_flow_or_block_style() {
    let snippets = one_value_of([
        ("a: &x 1\nb: *x\n", "b", "*x"),
        ("items:\n  - k: 1\n  - [2, 3]\n", "items.0", "k"),
        ("items:\n  - k: 1\n  - [2, 3]\n", "items.1", "["),
        ("key: {a: 1}\nnext: 1\n", "key", "{"),
        ("key:\n  - 2\nnext: 1\n", "key", "-"),
        ("key: 4\nnext: 1\n", "key", "4"),
        ("é: ü\nnext: 1\n", "é", "ü"),
    ]);
    check!().with_generator(snippets).exhaustive().for_each(
        |(text, at, starts)| {
            let source = ConfigSource::index_yaml("c.yml", text)?;
            let path = source
                .spans
                .keys()
                .find(|path| path.to_string() == *at)
                .ok_or(CaseError::Missing)?;
            let span = source.value_span_at(path);
            let from = source.file_text().get(span.offset()..);
            assert!(from.ok_or(CaseError::Missing)?.starts_with(starts));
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
            let error = ConfigSource::index_yaml("c.yml", &text)
                .err()
                .ok_or(CaseError::Missing)?;
            let ConfigError::Syntax { src, at, .. } = &error else {
                return Err(CaseError::Missing);
            };
            let contents =
                src.read_span(at, 0, 0).map_err(|_| CaseError::Missing)?;
            let found = (
                contents.line().checked_add(1),
                contents.column().checked_add(1),
            );
            assert_eq!(found, (lines.checked_add(1), pad.checked_add(3)));
            Ok::<(), CaseError>(())
        });
}

/// A config, and more keys to append to each of its paths.
#[derive(Debug, bolero_generator::TypeGenerator)]
struct ConfigWithKeys {
    /// The config the file holds.
    raw: RawConfig,
    /// The keys that make a path the file lacks.
    extra_keys: Vec<String>,
}

#[test]
fn a_path_the_file_lacks_is_placed_at_the_nearest_path_it_has() {
    check!().with_type::<ConfigWithKeys>().for_each(|placing| {
        if !PLACING_CASES.spend_case() {
            return Ok(());
        }
        let source = placing.raw.index_case()?;
        let bare = ConfigSource {
            spans: std::collections::BTreeMap::new(),
            ..source.clone()
        };
        source.spans.keys().for_each(|path| {
            let deeper = placing
                .extra_keys
                .iter()
                .fold(path.clone(), |built, key| built.with_key(key.as_str()));
            assert_eq!(source.key_span_at(&deeper), source.key_span_at(path));
            assert_eq!(bare.value_span_at(&deeper).offset(), 0);
        });
        Ok::<(), CaseError>(())
    });
}
