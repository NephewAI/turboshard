//! A signal stops a shard and every process it started, wherever in its run
//! the signal lands.

use nix::sys::signal::Signal;
use rstest::rstest;

use crate::helpers::binary_runner::cancel::{
    Cancellation, IgnoredInterrupt, PASSES, Point, SLEEPS, SLEEPS_AND_SYNCS,
    SYNCS,
};

#[rstest]
#[case::sigint_while_building(Signal::SIGINT)]
#[case::sigterm_while_building(Signal::SIGTERM)]
fn a_signal_while_the_run_is_built_starts_no_task(#[case] signal: Signal) {
    let outcome = Cancellation {
        signal,
        scripts: [SLEEPS; 4],
        gated: false,
        waits: &[Point::Build],
        started: 0,
    }
    .run_case();
    assert!(outcome.is_ok(), "{outcome:?}");
}

#[rstest]
#[case::sigint_in_the_first_wave(Signal::SIGINT)]
#[case::sigterm_in_the_first_wave(Signal::SIGTERM)]
fn a_signal_in_the_first_wave_stops_its_task(#[case] signal: Signal) {
    let outcome = Cancellation {
        signal,
        scripts: [SLEEPS_AND_SYNCS, SLEEPS, SLEEPS, SLEEPS],
        gated: false,
        waits: &[Point::Task],
        started: 1,
    }
    .run_case();
    assert!(outcome.is_ok(), "{outcome:?}");
}

#[rstest]
#[case::sigint_between_the_waves(Signal::SIGINT)]
#[case::sigterm_between_the_waves(Signal::SIGTERM)]
fn a_signal_between_the_waves_stops_the_setup_and_starts_no_task(
    #[case] signal: Signal,
) {
    let outcome = Cancellation {
        signal,
        scripts: [SYNCS, PASSES, SLEEPS, SLEEPS],
        gated: true,
        waits: &[Point::Task, Point::Setup],
        started: 0,
    }
    .run_case();
    assert!(outcome.is_ok(), "{outcome:?}");
}

#[rstest]
#[case::sigint_in_the_second_wave(Signal::SIGINT)]
#[case::sigterm_in_the_second_wave(Signal::SIGTERM)]
fn a_signal_in_the_second_wave_stops_its_task(#[case] signal: Signal) {
    let outcome = Cancellation {
        signal,
        scripts: [PASSES, PASSES, PASSES, SLEEPS_AND_SYNCS],
        gated: false,
        waits: &[Point::Task],
        started: 1,
    }
    .run_case();
    assert!(outcome.is_ok(), "{outcome:?}");
}

#[rstest]
#[case::sigint_while_a_setup_runs(Signal::SIGINT)]
#[case::sigterm_while_a_setup_runs(Signal::SIGTERM)]
fn a_signal_while_a_setup_runs_starts_no_task_that_needs_it(
    #[case] signal: Signal,
) {
    let outcome = Cancellation {
        signal,
        scripts: [PASSES, PASSES, SLEEPS, SLEEPS],
        gated: true,
        waits: &[Point::Setup],
        started: 0,
    }
    .run_case();
    assert!(outcome.is_ok(), "{outcome:?}");
}

#[test]
fn a_cancelled_setup_step_sees_sigint_when_the_shard_started_ignoring_it() {
    let outcome = IgnoredInterrupt::run_case();
    assert!(outcome.is_ok(), "{outcome:?}");
}
