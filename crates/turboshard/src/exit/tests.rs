//! Properties of exit codes and failures.

mod support;

use bolero::check;
use bolero_generator::TypeGenerator;

use self::support::Annotated;
use super::*;
use crate::actions::protocol::{
    Annotation, Level, Message, ProtocolError, RunnerFile, WorkflowCommand,
};
use crate::commands::{CommandError, GateError, InstallError};
use crate::environment::{EnvironmentError, Host, InputError, VarNames};
use crate::logging::LoggingError;

/// A classified error that exits 2.
#[derive(Debug, Clone, TypeGenerator)]
enum ConfigCase {
    /// An input error.
    NoCommand,
    /// Another input error.
    UnknownCommand(String),
    /// A gate error.
    NothingToJudge,
    /// An environment error.
    Missing,
    /// A runner file that isn't set, outside Actions.
    NoFile(RunnerFile),
    /// Install failing on a missing runner file.
    InstallNoFile(RunnerFile),
}

/// A classified error that exits 70.
#[derive(Debug, Clone, TypeGenerator)]
enum OtherCase {
    /// A command that isn't built.
    NotBuilt(Message),
    /// An install error.
    BadBinaryPath,
    /// A runner file that is set, then fails.
    Unwritable,
    /// A line that isn't a command.
    NotACommand(Message),
    /// A second logging setup.
    Reports,
    /// A panic.
    Panicked(Message),
}

/// A classified error, grouped by the exit it should get.
#[derive(Debug, Clone, TypeGenerator)]
enum Case {
    /// Exits 2.
    Config(ConfigCase),
    /// Exits 70.
    Other(OtherCase),
}

/// A classified error whose text is whatever a case says.
#[derive(Debug, Clone, thiserror::Error, TypeGenerator)]
#[error("{text}")]
struct Loud {
    /// What it says.
    text: Message,
}

/// A classified error that knows its place in a file.
#[derive(Debug, Clone, thiserror::Error, TypeGenerator)]
#[error("located")]
struct Located {
    /// Where it comes from.
    at: Location,
}

impl Classified for Loud {
    fn exit(&self) -> Exit {
        Exit::NoPool
    }
}

impl Classified for Located {
    fn exit(&self) -> Exit {
        Exit::Config
    }

    fn location(&self) -> Option<Location> {
        Some(self.at.clone())
    }
}

impl ConfigCase {
    /// The failure for this case.
    fn failure(&self) -> Failure {
        match self {
            Self::NoCommand => InputError::NoCommand.into(),
            Self::UnknownCommand(given) => InputError::UnknownCommand {
                given: given.as_str().into(),
            }
            .into(),
            Self::NothingToJudge => GateError::NothingToJudge.into(),
            Self::Missing => EnvironmentError::Missing {
                names: VarNames(vec!["GITHUB_SHA".into()]),
            }
            .into(),
            Self::NoFile(file) => ProtocolError::NoFile { file: *file }.into(),
            Self::InstallNoFile(file) => {
                InstallError::Protocol(ProtocolError::NoFile { file: *file })
                    .into()
            }
        }
    }
}

impl OtherCase {
    /// The failure for this case.
    fn failure(&self) -> Failure {
        match self {
            Self::NotBuilt(what) => {
                CommandError::NotBuilt { what: what.clone() }.into()
            }
            Self::BadBinaryPath => InstallError::BadBinaryPath.into(),
            Self::Unwritable => {
                ProtocolError::Io(io::Error::other("full")).into()
            }
            Self::NotACommand(line) => {
                ProtocolError::NotACommand { line: line.clone() }.into()
            }
            Self::Reports => LoggingError::Reports(eyre::InstallError).into(),
            Self::Panicked(message) => Panicked {
                message: message.to_string(),
            }
            .into(),
        }
    }
}

impl Case {
    /// The failure for this case and the exit it gets.
    fn failure(&self) -> (Failure, Exit) {
        match self {
            Self::Config(case) => (case.failure(), Exit::Config),
            Self::Other(case) => (case.failure(), Exit::Other),
        }
    }
}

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
        Exit::print(failure.report(), &mut out);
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
