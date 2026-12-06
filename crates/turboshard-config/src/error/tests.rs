use bolero::{check, one_value_of};
use miette::Diagnostic as _;

use super::serde_message::SerdeMessage;
use crate::tests::support::{CaseError, SampleCase};

#[test]
fn every_sample_message_reads_as_documented() {
    check!()
        .with_type::<SampleCase>()
        .exhaustive()
        .for_each(|sample| {
            insta::assert_snapshot!(
                format!("{sample:?}"),
                sample.render_report()?
            );
            Ok::<(), CaseError>(())
        });
}

#[test]
fn every_sample_points_into_its_file() {
    check!()
        .with_type::<SampleCase>()
        .exhaustive()
        .for_each(|sample| {
            let text = sample.config_yaml();
            let error = crate::LoadedConfig::parse_config_text("c.yml", &text)
                .err()
                .ok_or(CaseError::Missing)?;
            let related = error.related().into_iter().flatten();
            let labels: Vec<_> = error
                .labels()
                .into_iter()
                .flatten()
                .chain(related.flat_map(|each| {
                    each.labels().into_iter().flatten().collect::<Vec<_>>()
                }))
                .collect();
            assert!(!labels.is_empty());
            assert!(labels.iter().all(|label| label.offset() <= text.len()));
            Ok::<(), CaseError>(())
        });
}

#[test]
fn a_message_drops_its_path_only_when_the_path_is_one_word() {
    check!()
        .with_generator(one_value_of([
            ("key: value", "value"),
            ("two words: value", "two words: value"),
            ("`tick`: value", "`tick`: value"),
        ]))
        .exhaustive()
        .for_each(|(text, message)| {
            let read = SerdeMessage::from(*text);
            assert_eq!(read.message, *message);
        });
}
