//! Properties of the annotation layer.

mod raised;

use bolero::check;

use self::raised::Raised;
use crate::actions::protocol::WorkflowCommand;
use crate::environment::{Host, LogLevel};
use crate::logging::Logging;
use crate::logging::tests::support::Captured;

#[test]
fn a_warning_or_error_becomes_an_annotation_with_its_fields_and_reads_back() {
    check!().with_type::<Raised>().for_each(|raised| {
        let logging = Logging::with(LogLevel::Warn, Host::Github);
        let Captured { out, .. } = Captured::run(&logging, || raised.emit());
        let expected = WorkflowCommand::Annotation(
            raised.alarm.level(),
            raised.annotation.clone(),
        );
        assert_eq!(out, format!("{expected}\n"));
    });
}

#[test]
fn an_event_without_a_message_is_not_annotated() {
    check!().with_type::<Host>().for_each(|host| {
        let logging = Logging::with(LogLevel::Warn, *host);
        let Captured { out, .. } =
            Captured::run(&logging, || tracing::error!(line = 3_u32));
        assert_eq!(out, "");
    });
}

#[test]
fn negative_and_oversized_numbers_clamp_instead_of_failing() {
    check!()
        .with_type::<(i64, u64)>()
        .for_each(|(signed, unsigned)| {
            let logging = Logging::with(LogLevel::Warn, Host::Github);
            let Captured { out, .. } = Captured::run(&logging, || {
                tracing::warn!(line = *signed, col = *unsigned, "m");
            });
            let line = u32::try_from(*signed).unwrap_or(if *signed < 0 {
                0
            } else {
                u32::MAX
            });
            let col = u32::try_from(*unsigned).unwrap_or(u32::MAX);
            let expected = format!("::warning line={line},col={col}::m\n");
            assert_eq!(out, expected);
        });
}
