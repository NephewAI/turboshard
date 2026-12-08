//! The properties of the error messages: the documented samples and the
//! handling of serde's text.

use bolero::{check, one_value_of};

use super::serde_message::SerdeMessage;
use crate::lib_tests::helpers::config_cases::{CaseError, SampleCase};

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
