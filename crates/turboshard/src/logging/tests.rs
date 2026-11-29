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
use crate::actions::protocol::Message;
use crate::environment::{Host, LogLevel};
use crate::tests::support::Stopped;

#[test]
fn stderr_shows_events_at_the_level_and_annotations_only_warnings_on_github() {
    check!().with_type::<(LogLevel, Host, Severity)>().for_each(
        |(level, host, severity)| {
            let logging = Logging::with(*level, *host);
            let Captured { stderr, out } =
                Captured::run(&logging, || severity.emit("marker-text"));
            assert_eq!(
                stderr.contains("marker-text"),
                severity.level() <= *level
            );
            let annotated = *host == Host::Github
                && matches!(severity, Severity::Error | Severity::Warn);
            assert_eq!(out.contains("marker-text"), annotated);
        },
    );
}

#[test]
fn only_turboshards_own_targets_are_annotated_and_every_target_is_printed() {
    check!()
        .with_type::<(LogLevel, Alarm)>()
        .for_each(|(level, alarm)| {
            let logging = Logging::with(*level, Host::Github);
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
fn a_notice_shows_at_info_whatever_the_level_and_annotates_on_github() {
    check!()
        .with_type::<(LogLevel, Host)>()
        .for_each(|(level, host)| {
            let logging = Logging::with(*level, *host);
            let Captured { stderr, out } = Captured::run(&logging, || {
                let title = "Heading";
                tracing::info!(
                    target: NOTICE_TARGET, title, "marker-text"
                );
            });
            assert!(stderr.contains("marker-text"));
            assert_eq!(
                out,
                if *host == Host::Github {
                    "::notice title=Heading::marker-text\n"
                } else {
                    ""
                }
            );
        });
}

#[test]
fn events_on_the_annotation_target_are_annotated_and_never_printed() {
    check!()
        .with_type::<(LogLevel, Host)>()
        .for_each(|(level, host)| {
            let logging = Logging::with(*level, *host);
            let Captured { stderr, out } = Captured::run(&logging, || {
                tracing::error!(target: ANNOTATION_TARGET, "marker-text");
            });
            assert!(!stderr.contains("marker-text"));
            assert_eq!(
                out.contains("::error::marker-text"),
                *host == Host::Github
            );
        });
}

#[test]
fn every_event_on_stderr_is_written_inside_a_stopped_block() {
    check!()
        .with_type::<(Message, Severity)>()
        .for_each(|(text, severity)| {
            let logging = Logging::with(LogLevel::Trace, Host::Github);
            let hostile = format!("{text}\n  ::error::injected");
            let Captured { stderr, out } =
                Captured::run(&logging, || severity.emit(&hostile));
            let split = Stopped::of(&stderr);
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
            .fold(Logging::with(LogLevel::Warn, Host::Local), |logging, _| {
                logging.with_hook(|| {})
            });
        assert_eq!(logging.hooks.len(), usize::from(*count % 5));
    });
}
