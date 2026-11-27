use bolero::check;

use super::SpanIndex;
use crate::config::tests::support::CaseError;
use crate::config::{RawConfig, SourceText};

#[test]
fn every_key_path_spans_its_own_text() {
    check!().with_type::<RawConfig>().for_each(|raw| {
        let source = SourceText::from(serde_yaml_ng::to_string(raw)?);
        let spans = SpanIndex::from_yaml(&"c.yml".into(), &source)?;
        for (path, span) in spans.paths() {
            let key = source.covered(span.key).trim_matches(['\'', '"']);
            let named = path.last().map_or("", AsRef::as_ref);
            if span.key != span.value {
                assert_eq!(key, named, "{path} in\n{}", source.as_ref());
            }
            assert!(span.value.start <= span.value.end, "{path}");
        }
        Ok::<(), CaseError>(())
    });
}

#[test]
fn a_value_span_holds_the_spans_of_what_is_inside_it() {
    check!().with_type::<RawConfig>().for_each(|raw| {
        let source = SourceText::from(serde_yaml_ng::to_string(raw)?);
        let spans = SpanIndex::from_yaml(&"c.yml".into(), &source)?;
        for (path, span) in spans.paths() {
            let Some(parent) = path.parent().and_then(|p| spans.get(&p)) else {
                continue;
            };
            assert!(parent.value.start <= span.key.start, "{path}");
            assert!(span.value.end <= parent.value.end, "{path}");
        }
        Ok::<(), CaseError>(())
    });
}
