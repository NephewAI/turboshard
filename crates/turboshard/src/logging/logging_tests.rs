//! The subscriber that logging builds: what stderr shows, what is annotated
//! and what stays inside stopped blocks.

pub(crate) mod helpers;

use rstest::rstest;
use tracing_subscriber::filter::LevelFilter;

use self::helpers::CapturedOutput;
use super::{ANNOTATION_TARGET, LoggingSetup, NOTICE_TARGET};
use crate::environment::NoColor;
use crate::lib_tests::helpers::StoppedBlocks;

/// Raises an event whose message is the argument.
type Emit = fn(&str);

const AT_ERROR: Emit = |marker| tracing::error!("{marker}");
const AT_WARN: Emit = |marker| tracing::warn!("{marker}");
const AT_INFO: Emit = |marker| tracing::info!("{marker}");
const AT_DEBUG: Emit = |marker| tracing::debug!("{marker}");
const AT_TRACE: Emit = |marker| tracing::trace!("{marker}");

const FOREIGN_ERROR: Emit =
    |marker| tracing::error!(target: "hyper::client", "{marker}");
const FOREIGN_WARN: Emit =
    |marker| tracing::warn!(target: "hyper::client", "{marker}");

/// Runs `emit` under the subscriber that logs at `level`.
fn capture_event(level: LevelFilter, emit: Emit) -> CapturedOutput {
    let logging = LoggingSetup::with_level(level);
    CapturedOutput::run_under_subscriber(&logging, || emit("marker-text"))
}

#[rstest]
#[case::error_at_error(LevelFilter::ERROR, AT_ERROR, true)]
#[case::warn_below_error(LevelFilter::ERROR, AT_WARN, false)]
#[case::warn_at_warn(LevelFilter::WARN, AT_WARN, true)]
#[case::info_below_warn(LevelFilter::WARN, AT_INFO, false)]
#[case::info_at_info(LevelFilter::INFO, AT_INFO, true)]
#[case::debug_below_info(LevelFilter::INFO, AT_DEBUG, false)]
#[case::debug_at_debug(LevelFilter::DEBUG, AT_DEBUG, true)]
#[case::trace_below_debug(LevelFilter::DEBUG, AT_TRACE, false)]
#[case::trace_at_trace(LevelFilter::TRACE, AT_TRACE, true)]
#[case::error_at_trace(LevelFilter::TRACE, AT_ERROR, true)]
fn stderr_shows_events_at_or_above_the_level(
    #[case] level: LevelFilter,
    #[case] emit: Emit,
    #[case] shown: bool,
) {
    let output = capture_event(level, emit);
    assert_eq!(output.stderr.contains("marker-text"), shown);
}

#[rstest]
#[case::colored_by_default(NoColor::Unset, true)]
#[case::plain_when_asked(NoColor::Requested, false)]
fn stderr_is_colored_unless_no_color_asks_for_plain_text(
    #[case] no_color: NoColor,
    #[case] colored: bool,
) {
    let logging = LoggingSetup {
        no_color,
        ..LoggingSetup::with_level(LevelFilter::INFO)
    };
    let output = CapturedOutput::run_under_subscriber(&logging, || {
        AT_INFO("marker-text");
    });
    assert_eq!(output.stderr.contains('\u{1b}'), colored);
}

#[rstest]
#[case::error(LevelFilter::TRACE, AT_ERROR, true)]
#[case::warn(LevelFilter::TRACE, AT_WARN, true)]
#[case::info(LevelFilter::TRACE, AT_INFO, false)]
#[case::debug(LevelFilter::TRACE, AT_DEBUG, false)]
#[case::trace(LevelFilter::TRACE, AT_TRACE, false)]
#[case::warn_under_the_error_level(LevelFilter::ERROR, AT_WARN, true)]
#[case::info_under_the_error_level(LevelFilter::ERROR, AT_INFO, false)]
fn only_warnings_and_errors_are_annotated_whatever_the_level(
    #[case] level: LevelFilter,
    #[case] emit: Emit,
    #[case] annotated: bool,
) {
    let output = capture_event(level, emit);
    assert_eq!(output.out.contains("marker-text"), annotated);
}

#[rstest]
#[case::error_at_error(LevelFilter::ERROR, FOREIGN_ERROR, true)]
#[case::warn_below_error(LevelFilter::ERROR, FOREIGN_WARN, false)]
#[case::warn_at_warn(LevelFilter::WARN, FOREIGN_WARN, true)]
#[case::warn_at_trace(LevelFilter::TRACE, FOREIGN_WARN, true)]
fn only_turboshards_own_targets_are_annotated_and_every_target_is_printed(
    #[case] level: LevelFilter,
    #[case] emit: Emit,
    #[case] shown: bool,
) {
    let output = capture_event(level, emit);
    assert_eq!(output.out, "");
    assert_eq!(output.stderr.contains("marker-text"), shown);
}

#[rstest]
fn a_notice_shows_at_info_whatever_the_level_and_is_annotated(
    #[values(
        LevelFilter::ERROR,
        LevelFilter::WARN,
        LevelFilter::INFO,
        LevelFilter::DEBUG,
        LevelFilter::TRACE
    )]
    level: LevelFilter,
) {
    let output = capture_event(level, |marker| {
        let title = "Heading";
        tracing::info!(target: NOTICE_TARGET, title, "{marker}");
    });
    assert!(output.stderr.contains("marker-text"));
    assert_eq!(output.out, "::notice title=Heading::marker-text\n");
}

#[rstest]
fn events_on_the_annotation_target_are_annotated_and_never_printed(
    #[values(
        LevelFilter::ERROR,
        LevelFilter::WARN,
        LevelFilter::INFO,
        LevelFilter::DEBUG,
        LevelFilter::TRACE
    )]
    level: LevelFilter,
) {
    let output = capture_event(level, |marker| {
        tracing::error!(target: ANNOTATION_TARGET, "{marker}");
    });
    assert!(!output.stderr.contains("marker-text"));
    assert!(output.out.contains("::error::marker-text"));
}

/// Raises `emit` with a message that tries to forge a command and checks that
/// the forgery stays inside a stopped block, where `annotations` lines are
/// written outside.
fn assert_event_stays_stopped(text: &str, emit: Emit, annotations: usize) {
    let logging = LoggingSetup::with_level(LevelFilter::TRACE);
    let hostile = format!("{text}\n  ::error::injected");
    let CapturedOutput { stream, out, .. } =
        CapturedOutput::run_under_subscriber(&logging, || emit(&hostile));
    let split = StoppedBlocks::split_stop_blocks(&stream);
    assert!(split.open.is_none());
    assert!(split.outside.iter().all(|line| line.starts_with("::")));
    assert!(
        split
            .inside
            .iter()
            .any(|line| line.contains("::error::injected"))
    );
    assert_eq!(out.matches('\n').count(), annotations);
    assert_eq!(
        out.split('\n').filter(|line| !line.is_empty()).count(),
        annotations
    );
}

#[rstest]
#[case::error(AT_ERROR, 1)]
#[case::warn(AT_WARN, 1)]
#[case::info(AT_INFO, 0)]
#[case::debug(AT_DEBUG, 0)]
#[case::trace(AT_TRACE, 0)]
fn an_event_with_a_forged_command_line_is_written_inside_a_stopped_block(
    #[case] emit: Emit,
    #[case] annotations: usize,
) {
    assert_event_stays_stopped("plain", emit, annotations);
}

#[rstest]
fn an_event_without_a_command_line_is_written_without_stop_markers(
    #[values(AT_INFO, AT_DEBUG, AT_TRACE)] emit: Emit,
) {
    let output = capture_event(LevelFilter::TRACE, emit);
    assert!(output.stream.contains("marker-text"));
    assert!(!output.stream.contains("stop-commands"));
    assert_eq!(output.out, "");
}

#[rstest]
fn text_that_looks_like_a_command_stays_inside_its_stopped_block(
    #[values(
        "",
        "two\nlines",
        "::warning::forged",
        "::stop-commands::token",
        "  ::notice::indented"
    )]
    text: &str,
) {
    assert_event_stays_stopped(text, AT_ERROR, 1);
}
