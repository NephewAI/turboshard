//! The application, short of the process itself.

use rstest::rstest;

use super::*;
use crate::lib_tests::helpers::hosted_step_variables;
use crate::lib_tests::helpers::{CaptureBuffer, StoppedBlocks};
use crate::logging::LoggingSetup;
use tracing_subscriber::filter::LevelFilter;

/// Runs the application's command on a step whose action inputs are `inputs`.
fn run_application_on(inputs: &[(&str, &str)]) -> eyre::Result<()> {
    let set = |(name, value): &(&str, &str)| {
        (String::from(*name), String::from(*value))
    };
    let variables = hosted_step_variables(inputs.iter().map(set));
    let environment = ProcessEnvironment::from_pairs(variables).unwrap();
    ActionApplication { environment }.run_command()
}

#[rstest]
#[case::fail_alone("held", "", Err("the gate failed: held"))]
#[case::fail_beats_pass("held", "fine", Err("the gate failed: held"))]
#[case::pass_alone("", "fine", Ok(()))]
#[case::blank_fail_gives_way("  \n\t", "fine", Ok(()))]
#[case::neither("", "", Err("the gate has nothing to judge"))]
#[case::both_blank(" ", "\u{a0}\n", Err("the gate has nothing to judge"))]
fn a_gate_fails_by_fail_then_passes_by_pass_and_with_neither_is_an_error(
    #[case] fail: &str,
    #[case] pass: &str,
    #[case] expected: Result<(), &str>,
) {
    let ran = run_application_on(&[
        ("INPUT_COMMAND", "gate"),
        ("INPUT_FAIL", fail),
        ("INPUT_PASS", pass),
    ]);
    match (ran, expected) {
        (Ok(()), Ok(())) => {}
        (Err(report), Err(start)) => {
            assert!(report.to_string().starts_with(start), "{report}");
        }
        (ran, expected) => panic!("{ran:?} is not {expected:?}"),
    }
}

#[rstest]
#[case::missing(&[])]
#[case::empty(&[("INPUT_COMMAND", "")])]
#[case::unknown(&[("INPUT_COMMAND", "nope")])]
#[case::wrong_case(&[("INPUT_COMMAND", "Gate")])]
fn an_unknown_or_missing_command_is_an_error(#[case] inputs: &[(&str, &str)]) {
    assert!(run_application_on(inputs).is_err());
}

#[rstest]
#[case::word("boom")]
#[case::digits("40404")]
fn a_failure_is_annotated_before_commands_stop_on_the_same_stream(
    #[case] marker: &str,
) {
    let stream = CaptureBuffer::default();
    let subscriber = LoggingSetup::with_level(LevelFilter::ERROR)
        .build_subscriber(stream.clone());
    tracing::subscriber::with_default(subscriber, || {
        ActionApplication::annotate_then_stop(
            &eyre::eyre!(marker.to_owned()),
            stream.clone(),
        );
    });
    let written = stream.written_text();
    let split = StoppedBlocks::split_stop_blocks(&written);
    assert!(split.open.is_some());
    let annotated = split
        .outside
        .iter()
        .any(|line| line.starts_with("::error::") && line.contains(marker));
    assert!(annotated, "{written:?}");
}
