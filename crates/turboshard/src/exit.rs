//! Exit codes and failures: a command fails with a classified error or not at all.

use std::fmt::Display;
use std::io::{self, Write as _};
use std::panic::PanicHookInfo;
use std::process::ExitCode;

use bolero_generator::TypeGenerator;

use crate::actions::protocol::{Column, Line, SourcePath};
use crate::environment::Host;
use crate::logging::{ANNOTATION_TARGET, Defused, Logging};

/// The documented exit codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum Exit {
    /// 0: the command succeeded, including an empty plan.
    Success,
    /// 1: a task failed in run, or the gate failed.
    TaskFailed,
    /// 2: a config, tag, template or input error.
    Config,
    /// 3: a task has no eligible pool, or a group can't fit under max.
    NoPool,
    /// 4: turbo failed or disagreed.
    Turbo,
    /// 70: a bug, or a service failing past its retries.
    Other,
}

/// Where in a file an error comes from.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct Location {
    /// The file.
    pub file: SourcePath,
    /// The line.
    pub line: Line,
    /// The column.
    pub column: Column,
}

/// An error type that decides the exit code, and may know its file and line.
pub trait Classified: std::error::Error + Send + Sync + 'static {
    /// The code a failure holding this error exits with.
    fn exit(&self) -> Exit;

    /// Where in a file the error comes from, if it comes from one.
    fn location(&self) -> Option<Location> {
        None
    }
}

/// How a command fails: an exit code and a report, built only from a classified error.
///
/// # Examples
///
/// ```compile_fail
/// use turboshard::exit::Failure;
///
/// // An error that says no exit code can't become a failure.
/// let failure: Failure = std::io::Error::other("unclassified").into();
/// ```
#[derive(Debug)]
pub struct Failure {
    /// The code the process exits with.
    exit: Exit,
    /// Where the error comes from, if it knows.
    location: Option<Location>,
    /// The error and the context wrapped round it, with its span trace.
    report: eyre::Report,
}

/// Adds context to a result's error, keeping its class.
pub trait Context<T> {
    /// Wraps the error in a message, which prints above it.
    fn context<C>(self, context: C) -> Result<T, Failure>
    where
        C: Display + Send + Sync + 'static;
}

/// Whether tracing is installed to raise the annotation, or the report must do it itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Logs {
    /// A subscriber is installed and annotates on GitHub.
    Installed,
    /// Nothing is installed yet, as when the environment didn't read; annotate on this host.
    Absent(Host),
}

/// A panic, reported like any other failure.
#[derive(Debug, thiserror::Error)]
#[error("{message}")]
struct Panicked {
    /// What the panic said and where.
    message: String,
}

impl<E: Classified> From<E> for Failure {
    fn from(error: E) -> Self {
        Self {
            exit: error.exit(),
            location: error.location(),
            report: eyre::Report::new(error),
        }
    }
}

impl<T, E: Into<Failure>> Context<T> for Result<T, E> {
    fn context<C>(self, context: C) -> Result<T, Failure>
    where
        C: Display + Send + Sync + 'static,
    {
        self.map_err(|error| {
            let failure = error.into();
            Failure {
                report: failure.report.wrap_err(context),
                ..failure
            }
        })
    }
}

impl Failure {
    /// The code the process exits with.
    #[must_use]
    pub const fn exit(&self) -> Exit {
        self.exit
    }

    /// Where the error comes from, if it knows.
    #[must_use]
    pub const fn location(&self) -> Option<&Location> {
        self.location.as_ref()
    }

    /// The error, its context and its span trace.
    pub const fn report(&self) -> &eyre::Report {
        &self.report
    }
}

impl Classified for Panicked {
    fn exit(&self) -> Exit {
        Exit::Other
    }
}

impl Logs {
    /// What is true of this process now: whether a global subscriber is set, and the host if not.
    #[must_use]
    pub fn now() -> Self {
        if tracing::dispatcher::has_been_set() {
            Self::Installed
        } else {
            Self::Absent(Host::of_process())
        }
    }
}

impl Exit {
    /// The code as the number the process exits with.
    const fn number(self) -> u8 {
        match self {
            Self::Success => 0,
            Self::TaskFailed => 1,
            Self::Config => 2,
            Self::NoPool => 3,
            Self::Turbo => 4,
            Self::Other => 70,
        }
    }

    /// The process exit code.
    #[must_use]
    pub fn code(self) -> ExitCode {
        ExitCode::from(self.number())
    }

    /// Prints the failure, raises it for the annotation layer, and returns its code.
    #[must_use]
    pub fn report(failure: &Failure, logs: Logs) -> ExitCode {
        Self::emit(failure, logs);
        failure.exit.code()
    }

    /// Prints the failure and raises it for the annotation layer.
    fn emit(failure: &Failure, logs: Logs) {
        Self::print(&failure.report, io::stderr().lock());
        Self::annotate(failure, logs);
    }

    /// Writes the report as color-eyre prints it, defused: the chain, advice and span trace.
    fn print(report: &eyre::Report, out: impl io::Write) {
        let mut out = Defused::new(out);
        writeln!(out, "{report:?}").ok();
    }

    /// Raises the annotation through the installed subscriber, or through a throwaway one.
    fn annotate(failure: &Failure, logs: Logs) {
        match logs {
            Logs::Installed => Self::raise(failure),
            Logs::Absent(host) => {
                let subscriber =
                    Logging::with(crate::environment::LogLevel::Warn, host)
                        .subscriber(io::sink, io::stdout());
                tracing::subscriber::with_default(subscriber, || {
                    Self::raise(failure);
                });
            }
        }
    }

    /// Raises an error event on the annotation target, at the error's file and line.
    fn raise(failure: &Failure) {
        let location = failure.location.as_ref();
        let file = location.map(|at| tracing::field::display(&at.file));
        let line = location.map(|at| at.line.0);
        let col = location.map(|at| at.column.0);
        let report = &failure.report;
        tracing::error!(target: ANNOTATION_TARGET, file, line, col, "{report:#}");
    }

    /// Sets a panic hook that reports the panic and exits 70, which `panic = "abort"` would otherwise skip.
    pub fn install_panic_hook() {
        std::panic::set_hook(Box::new(|info: &PanicHookInfo<'_>| {
            let failure = Failure::from(Panicked {
                message: info.to_string(),
            });
            Self::emit(&failure, Logs::now());
            std::process::exit(i32::from(Self::Other.number()));
        }));
    }
}

#[cfg(test)]
mod tests;
