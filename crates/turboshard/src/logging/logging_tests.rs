//! Properties of the subscriber logging builds.

pub mod alarm;
pub mod foreign;
pub mod logging_captures;
pub mod quiet;
pub mod raise;
pub mod severity;

use bolero::check;

use self::alarm::AlarmLevel;
use self::logging_captures::CapturedOutput;
use self::severity::EventSeverity;
use super::{ANNOTATION_TARGET, LoggingSetup, NOTICE_TARGET};
use crate::environment::NoColor;
use crate::lib_tests::shared_mocks::StoppedBlocks;
use crate::lib_tests::shared_mocks::generate_log_levels;
use tracing_subscriber::filter::LevelFilter;

#[test]
fn stderr_shows_events_at_the_level_and_annotates_only_warnings_and_errors() {
    check!()
        .with_generator((
            generate_log_levels(),
            bolero::produce::<EventSeverity>(),
            bolero::produce::<NoColor>(),
        ))
        .for_each(|(level, severity, no_color)| {
            let logging = LoggingSetup {
                no_color: *no_color,
                ..LoggingSetup::with_level(*level)
            };
            let CapturedOutput { stderr, out, .. } =
                CapturedOutput::run_under_subscriber(&logging, || {
                    severity.emit_event("marker-text");
                });
            let shown = severity.to_log_level() <= *level;
            assert_eq!(stderr.contains("marker-text"), shown);
            let colored = shown && *no_color == NoColor::Unset;
            assert_eq!(stderr.contains('\u{1b}'), colored);
            let annotated =
                matches!(severity, EventSeverity::Error | EventSeverity::Warn);
            assert_eq!(out.contains("marker-text"), annotated);
        });
}

#[test]
fn only_turboshards_own_targets_are_annotated_and_every_target_is_printed() {
    check!()
        .with_generator((
            generate_log_levels(),
            bolero::produce::<AlarmLevel>(),
        ))
        .for_each(|(level, alarm)| {
            let logging = LoggingSetup::with_level(*level);
            let CapturedOutput { stderr, out, .. } =
                CapturedOutput::run_under_subscriber(&logging, || {
                    alarm.raise_from_foreign_crate();
                });
            assert_eq!(out, "");
            let shown = match alarm {
                AlarmLevel::Error => true,
                AlarmLevel::Warning => *level >= LevelFilter::WARN,
            };
            assert_eq!(stderr.contains("foreign"), shown);
        });
}

#[test]
fn a_notice_shows_at_info_whatever_the_level_and_is_annotated() {
    check!()
        .with_generator(generate_log_levels())
        .for_each(|level| {
            let logging = LoggingSetup::with_level(*level);
            let CapturedOutput { stderr, out, .. } =
                CapturedOutput::run_under_subscriber(&logging, || {
                    let title = "Heading";
                    tracing::info!(target: NOTICE_TARGET, title, "marker-text");
                });
            assert!(stderr.contains("marker-text"));
            assert_eq!(out, "::notice title=Heading::marker-text\n");
        });
}

#[test]
fn events_on_the_annotation_target_are_annotated_and_never_printed() {
    check!()
        .with_generator(generate_log_levels())
        .for_each(|level| {
            let logging = LoggingSetup::with_level(*level);
            let CapturedOutput { stderr, out, .. } =
                CapturedOutput::run_under_subscriber(&logging, || {
                    tracing::error!(target: ANNOTATION_TARGET, "marker-text");
                });
            assert!(!stderr.contains("marker-text"));
            assert!(out.contains("::error::marker-text"));
        });
}

#[test]
fn every_event_on_stderr_is_written_inside_a_stopped_block() {
    check!().with_type::<(String, EventSeverity)>().for_each(
        |(text, severity)| {
            let logging = LoggingSetup::with_level(LevelFilter::TRACE);
            let hostile = format!("{text}\n  ::error::injected");
            let CapturedOutput { stream, out, .. } =
                CapturedOutput::run_under_subscriber(&logging, || {
                    severity.emit_event(&hostile);
                });
            let split = StoppedBlocks::split_stop_blocks(&stream);
            assert!(split.open.is_none());
            assert!(split.outside.iter().all(|line| line.starts_with("::")));
            assert!(
                split
                    .inside
                    .iter()
                    .any(|line| line.contains("::error::injected"))
            );
            let written = out.split('\n').filter(|line| !line.is_empty());
            let annotations =
                matches!(severity, EventSeverity::Error | EventSeverity::Warn);
            assert_eq!(written.count(), usize::from(annotations));
            assert_eq!(out.matches('\n').count(), usize::from(annotations));
        },
    );
}
