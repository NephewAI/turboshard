//! Properties of exit codes and reports.

use bolero::check;
use bolero_generator::TypeGenerator;

use super::*;
use crate::actions::protocol::{
    Annotation, Capture, Level, Message, ProtocolError, WorkflowCommand,
};
use crate::environment::{Host, LogLevel, VarNames};
use crate::logging::Logging;

/// A known or foreign error, and the exit it should get.
#[derive(Debug, Clone, TypeGenerator)]
enum Case {
    /// An input error.
    NoCommand,
    /// Another input error.
    UnknownCommand(String),
    /// A gate error.
    NothingToJudge,
    /// An environment error.
    Missing,
    /// A command that isn't built.
    NotBuilt(Message),
    /// An install error.
    BadBinaryPath,
    /// An error turboshard has no type for, however it reads.
    Foreign(String),
}

/// A registered error that wraps another.
#[derive(Debug, thiserror::Error)]
#[error("outer")]
struct Outer {
    /// The error it wraps.
    #[source]
    inner: Inner,
}

/// A registered error at the bottom of a chain.
#[derive(Debug, thiserror::Error)]
#[error("inner")]
struct Inner;

/// An unregistered error that wraps another.
#[derive(Debug, thiserror::Error)]
#[error("wrapper")]
struct Wrapper {
    /// The error it wraps.
    #[source]
    inner: Inner,
}

/// A registered error that knows its place in a file.
#[derive(Debug, Clone, thiserror::Error, TypeGenerator)]
#[error("located")]
struct Located {
    /// Where it comes from.
    at: Location,
}

impl Classified for Outer {
    fn exit(&self) -> Exit {
        Exit::NoPool
    }
}

impl Classified for Inner {
    fn exit(&self) -> Exit {
        Exit::Turbo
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

impl Case {
    /// The report for this case and the exit it gets.
    fn report(&self) -> (eyre::Report, Exit) {
        match self {
            Self::NoCommand => (InputError::NoCommand.into(), Exit::Config),
            Self::UnknownCommand(given) => {
                let error = InputError::UnknownCommand {
                    given: given.as_str().into(),
                };
                (error.into(), Exit::Config)
            }
            Self::NothingToJudge => {
                (GateError::NothingToJudge.into(), Exit::Config)
            }
            Self::Missing => {
                let names = VarNames(vec!["GITHUB_SHA".into()]);
                (EnvironmentError::Missing { names }.into(), Exit::Config)
            }
            Self::NotBuilt(what) => (
                CommandError::NotBuilt { what: what.clone() }.into(),
                Exit::Other,
            ),
            Self::BadBinaryPath => {
                (InstallError::BadBinaryPath.into(), Exit::Other)
            }
            Self::Foreign(text) => {
                (io::Error::other(text.clone()).into(), Exit::Other)
            }
        }
    }
}

#[test]
fn every_error_exits_by_its_type_through_any_chain_of_wrap_err() {
    check!()
        .with_type::<(Case, Vec<String>)>()
        .for_each(|(case, contexts)| {
            let (mut report, expected) = case.report();
            for context in contexts {
                report = report.wrap_err(context.clone());
            }
            assert_eq!(Exit::of(&report), expected);
        });
}

#[test]
fn the_outermost_registered_error_decides_whatever_order_the_probes_come_in() {
    check!()
        .with_type::<(Vec<String>, bool)>()
        .for_each(|(contexts, swap)| {
            let mut report = eyre::Report::new(Outer { inner: Inner });
            for context in contexts {
                report = report.wrap_err(context.clone());
            }
            let probes = [Probe::of::<Inner>(), Probe::of::<Outer>()];
            let probes = if *swap {
                [probes[1], probes[0]]
            } else {
                probes
            };
            let found = Exit::classify(&report, &probes);
            assert_eq!(
                found.map(|f| (f.exit, f.depth)),
                Some((Exit::NoPool, contexts.len()))
            );
        });
}

#[test]
fn a_registered_error_is_found_below_one_that_is_not() {
    check!().with_type::<Vec<String>>().for_each(|contexts| {
        let mut report = eyre::Report::new(Wrapper { inner: Inner });
        for context in contexts {
            report = report.wrap_err(context.clone());
        }
        let found = Exit::classify(
            &report,
            &[Probe::of::<Inner>(), Probe::of::<Outer>()],
        );
        assert_eq!(found.map(|f| f.exit), Some(Exit::Turbo));
        assert_eq!(Exit::of(&report), Exit::Other);
    });
}

#[test]
fn a_report_raises_one_error_annotation_at_the_errors_file_and_line() {
    check!().with_type::<(Located, Vec<String>)>().for_each(
        |(located, contexts)| {
            let mut report = eyre::Report::new(located.clone());
            for context in contexts {
                report = report.wrap_err(context.clone());
            }
            let annotations = Capture::default();
            let logging = Logging::with(LogLevel::Warn, Host::Github);
            let subscriber =
                logging.subscriber(Capture::default(), annotations.clone());
            tracing::subscriber::with_default(subscriber, || {
                Exit::annotate(&report, &[Probe::of::<Located>()]);
            });
            let text = annotations.contents().to_string();
            let command =
                text.trim_end_matches('\n').parse::<WorkflowCommand>()?;
            let WorkflowCommand::Annotation(level, annotation) = command else {
                return Err(ProtocolError::NotACommand {
                    line: Message::from(text),
                });
            };
            assert_eq!(level, Level::Error);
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
        let (report, _) = case.report();
        let annotations = Capture::default();
        let logging = Logging::with(LogLevel::Warn, Host::Github);
        let subscriber =
            logging.subscriber(Capture::default(), annotations.clone());
        tracing::subscriber::with_default(subscriber, || {
            Exit::annotate(&report, KNOWN);
        });
        let expected = Annotation::new(Message::from(format!("{report:#}")));
        let line = WorkflowCommand::Annotation(Level::Error, expected);
        assert_eq!(annotations.contents().to_string(), format!("{line}\n"));
    });
}

#[test]
fn the_report_prints_as_debug_and_the_code_is_the_documented_number() {
    check!()
        .with_type::<(Case, Exit)>()
        .for_each(|(case, exit)| {
            let (report, _) = case.report();
            let mut out = vec![];
            Exit::print(&report, &mut out);
            assert_eq!(String::from_utf8_lossy(&out), format!("{report:?}\n"));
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
fn reporting_exits_by_the_errors_type() {
    check!()
        .with_type::<Case>()
        .with_iterations(8)
        .for_each(|case| {
            let (report, expected) = case.report();
            assert_eq!(
                format!("{:?}", Exit::report(&report)),
                format!("{:?}", expected.code())
            );
        });
}
