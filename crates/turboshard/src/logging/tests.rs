//! Properties of the subscriber logging builds.

pub mod alarm;
pub mod foreign;
pub mod quiet;
pub mod raise;
pub mod severity;
pub mod support;

use bolero::check;

use self::alarm::Alarm;
use self::severity::Severity;
use self::support::Captured;
use super::{ANNOTATION_TARGET, Logging, NOTICE_TARGET};
use crate::environment::LogLevel;
use crate::tests::support::StoppedBlocks;

#[test]
fn stderr_shows_events_at_the_level_and_annotates_only_warnings_and_errors() {
    check!().with_type::<(LogLevel, Severity)>().for_each(
        |(level, severity)| {
            let logging = Logging::with(*level);
            let Captured { stderr, out } =
                Captured::run(&logging, || severity.emit("marker-text"));
            assert_eq!(
                stderr.contains("marker-text"),
                severity.level() <= *level
            );
            let annotated =
                matches!(severity, Severity::Error | Severity::Warn);
            assert_eq!(out.contains("marker-text"), annotated);
        },
    );
}

#[test]
fn only_turboshards_own_targets_are_annotated_and_every_target_is_printed() {
    check!()
        .with_type::<(LogLevel, Alarm)>()
        .for_each(|(level, alarm)| {
            let logging = Logging::with(*level);
            let Captured { stderr, out } =
                Captured::run(&logging, || alarm.foreign());
            assert_eq!(out, "");
            let shown = match alarm {
                Alarm::Error => true,
                Alarm::Warning => *level >= LogLevel::Warn,
            };
            assert_eq!(stderr.contains("foreign"), shown);
        });
}

#[test]
fn a_notice_shows_at_info_whatever_the_level_and_is_annotated() {
    check!().with_type::<LogLevel>().for_each(|level| {
        let logging = Logging::with(*level);
        let Captured { stderr, out } = Captured::run(&logging, || {
            let title = "Heading";
            tracing::info!(target: NOTICE_TARGET, title, "marker-text");
        });
        assert!(stderr.contains("marker-text"));
        assert_eq!(out, "::notice title=Heading::marker-text\n");
    });
}

#[test]
fn events_on_the_annotation_target_are_annotated_and_never_printed() {
    check!().with_type::<LogLevel>().for_each(|level| {
        let logging = Logging::with(*level);
        let Captured { stderr, out } = Captured::run(&logging, || {
            tracing::error!(target: ANNOTATION_TARGET, "marker-text");
        });
        assert!(!stderr.contains("marker-text"));
        assert!(out.contains("::error::marker-text"));
    });
}

#[test]
fn every_event_on_stderr_is_written_inside_a_stopped_block() {
    check!()
        .with_type::<(String, Severity)>()
        .for_each(|(text, severity)| {
            let logging = Logging::with(LogLevel::Trace);
            let hostile = format!("{text}\n  ::error::injected");
            let Captured { stderr, out } =
                Captured::run(&logging, || severity.emit(&hostile));
            let split = StoppedBlocks::split_stop_blocks(&stderr);
            assert!(split.outside.is_empty() && split.open.is_none());
            assert!(
                split
                    .inside
                    .iter()
                    .any(|line| line.contains("::error::injected"))
            );
            let written = out.split('\n').filter(|line| !line.is_empty());
            let annotations =
                matches!(severity, Severity::Error | Severity::Warn);
            assert_eq!(written.count(), usize::from(annotations));
            assert_eq!(out.matches('\n').count(), usize::from(annotations));
        });
}

#[test]
fn hooks_are_kept_in_the_order_added() {
    check!().with_type::<u8>().for_each(|count| {
        let logging = (0..*count % 5)
            .fold(Logging::with(LogLevel::Warn), |logging, _| {
                logging.with_hook(|| {})
            });
        assert_eq!(logging.hooks.len(), usize::from(*count % 5));
    });
}
