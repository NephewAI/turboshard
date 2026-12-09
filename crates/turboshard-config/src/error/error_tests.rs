//! The properties of the error messages: the documented samples.

use bolero::check;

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
