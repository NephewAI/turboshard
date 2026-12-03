use bolero::{check, one_value_of};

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
fn every_sample_fails_at_its_line() {
    check!()
        .with_type::<SampleCase>()
        .exhaustive()
        .for_each(|sample| {
            let text = crate::SourceText::from(sample.config_yaml());
            let error =
                crate::LoadedConfig::parse_config_text(&"c.yml".into(), text)
                    .err()
                    .ok_or(CaseError::Missing)?;
            let at = error.source_place().ok_or(CaseError::Missing)?;
            assert!(at.line.0 >= 1 && at.column.0 >= 1);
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
