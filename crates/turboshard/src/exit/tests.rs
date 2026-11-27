//! Properties of exit codes and failures.

mod cases;
mod support;

use std::process::ExitCode;

use bolero::check;

use self::cases::{Case, Located, Loud};
use self::support::Annotated;
use super::emission::Emission;
use super::{Context, Exit, Failure, Logs};
use crate::actions::protocol::{
    Annotation, Level, Message, ProtocolError, WorkflowCommand,
};
use crate::environment::Host;

#[test]
fn every_classified_error_exits_by_its_class_through_any_chain_of_context() {
    check!()
        .with_type::<(Case, Vec<String>)>()
        .for_each(|(case, contexts)| {
            let (failure, expected) = case.failure();
            let wrapped: Result<(), Failure> = Err(failure);
            let wrapped = contexts
                .iter()
                .fold(wrapped, |result, text| result.context(text.clone()));
            let Err(failure) = wrapped else { return };
            assert_eq!(failure.exit(), expected);
        });
}

#[test]
fn a_failures_location_survives_the_context_wrapped_round_it() {
    check!().with_type::<(Located, Vec<String>)>().for_each(
        |(located, contexts)| {
            let wrapped: Result<(), Failure> = Err(located.clone().into());
            let wrapped = contexts
                .iter()
                .fold(wrapped, |result, text| result.context(text.clone()));
            let Err(failure) = wrapped else { return };
            assert_eq!(failure.location(), Some(&located.at));
            assert_eq!(failure.exit(), Exit::Config);
            let printed = format!("{:?}", failure.report());
            assert!(contexts.iter().all(|text| printed.contains(text)));
        },
    );
}

#[test]
fn a_failure_raises_one_error_annotation_at_the_errors_file_and_line() {
    check!().with_type::<(Located, Vec<String>)>().for_each(
        |(located, contexts)| {
            let wrapped: Result<(), Failure> = Err(located.clone().into());
            let wrapped = contexts
                .iter()
                .fold(wrapped, |result, text| result.context(text.clone()));
            let Err(failure) = wrapped else { return Ok(()) };
            let text = Annotated::text(&failure);
            let command =
                text.trim_end_matches('\n').parse::<WorkflowCommand>()?;
            let WorkflowCommand::Annotation(level, annotation) = command else {
                return Err(ProtocolError::NotACommand {
                    line: Message::from(text),
                });
            };
            assert_eq!(level, Level::Error);
            let report = failure.report();
            assert_eq!(annotation.message.to_string(), format!("{report:#}"));
            assert_eq!(annotation.file.as_ref(), Some(&located.at.file));
            assert_eq!(annotation.line, Some(located.at.line));
            assert_eq!(annotation.col, Some(located.at.column));
            Ok(())
        },
    );
}

#[test]
fn an_error_without_a_location_is_annotated_without_one() {
    check!().with_type::<Case>().for_each(|case| {
        let (failure, _) = case.failure();
        let report = failure.report();
        let expected = Annotation::new(Message::from(format!("{report:#}")));
        let line = WorkflowCommand::Annotation(Level::Error, expected);
        assert_eq!(Annotated::text(&failure), format!("{line}\n"));
    });
}

#[test]
fn a_report_prints_as_debug_and_no_line_of_it_starts_a_workflow_command() {
    check!().with_type::<Loud>().for_each(|loud| {
        let failure = Failure::from(loud.clone());
        let mut out = vec![];
        Emission::new(&failure, Logs::Installed).print(&mut out);
        let printed = String::from_utf8_lossy(&out).into_owned();
        let plain = format!("{:?}\n", failure.report());
        assert_eq!(printed.replace('\u{200b}', ""), plain);
        let mut lines = printed.split(['\r', '\n']);
        assert!(lines.all(|line| !line.trim_start().starts_with("::")));
    });
}

#[test]
fn the_code_is_the_documented_number() {
    check!().with_type::<Exit>().exhaustive().for_each(|exit| {
        let documented = match exit {
            Exit::Success => 0,
            Exit::TaskFailed => 1,
            Exit::Config => 2,
            Exit::NoPool => 3,
            Exit::Turbo => 4,
            Exit::Other => 70,
        };
        assert_eq!(
            format!("{:?}", exit.code()),
            format!("{:?}", ExitCode::from(documented))
        );
    });
}

#[test]
fn reporting_exits_by_the_errors_class() {
    check!()
        .with_type::<Case>()
        .with_iterations(8)
        .for_each(|case| {
            let (failure, expected) = case.failure();
            let code = Exit::report(&failure, Logs::Absent(Host::Local));
            assert_eq!(format!("{code:?}"), format!("{:?}", expected.code()));
        });
}
