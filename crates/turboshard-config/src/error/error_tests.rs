//! The properties of the error messages: the documented samples.

use bolero::check;

use crate::error::NameKind;
use crate::lib_tests::helpers::config_cases::{CaseError, SampleCase};

#[test]
fn every_kind_of_name_reads_as_what_it_names_and_helps_with_its_own_list() {
    check!()
        .with_type::<NameKind>()
        .exhaustive()
        .for_each(|kind| {
            let said = match kind {
                NameKind::Capability => "capability",
                NameKind::Setup => "setup capability",
                NameKind::Pool => "pool",
                NameKind::Hook => "plan hook",
            };
            assert_eq!(kind.to_string(), said);
            let help = kind.describe_fix("x", None, &[String::from("known")]);
            assert!(help.contains("known"));
        });
}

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
