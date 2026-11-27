use bolero::check;

use crate::config::tests::support::{CaseError, Sample};
use crate::exit::{Classified, Exit};

#[test]
fn every_sample_message_reads_as_documented() {
    check!()
        .with_type::<Sample>()
        .exhaustive()
        .for_each(|sample| {
            insta::assert_snapshot!(format!("{sample:?}"), sample.report()?);
            Ok::<(), CaseError>(())
        });
}

#[test]
fn every_sample_exits_with_the_config_code_at_its_line() {
    check!()
        .with_type::<Sample>()
        .exhaustive()
        .for_each(|sample| {
            let text = crate::config::SourceText::from(sample.yaml());
            let error = crate::config::Loaded::parse(&"c.yml".into(), text)
                .err()
                .ok_or(CaseError::Missing)?;
            assert_eq!(error.exit(), Exit::Config);
            let at = error.location().ok_or(CaseError::Missing)?;
            assert!(at.line.0 >= 1 && at.column.0 >= 1);
            Ok::<(), CaseError>(())
        });
}
