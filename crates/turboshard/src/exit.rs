//! Exit codes and reports, chosen from an error's type, never its text.

use std::io::{self, Write};
use std::process::ExitCode;

use bolero_generator::TypeGenerator;

use crate::actions::protocol::{Column, Line, SourcePath};
use crate::commands::{CommandError, GateError, InstallError};
use crate::environment::{EnvironmentError, InputError};
use crate::logging::ANNOTATION_TARGET;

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
pub trait Classified: std::error::Error + 'static {
    /// The code a report holding this error exits with.
    fn exit(&self) -> Exit;

    /// Where in a file the error comes from, if it comes from one.
    fn location(&self) -> Option<Location> {
        None
    }
}

/// What a probe found in a report's chain.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Found {
    /// How far down the chain the error sits; the outermost decides.
    depth: usize,
    /// Its exit code.
    exit: Exit,
    /// Its file and line.
    location: Option<Location>,
}

/// Looks for one registered error type in a report's chain.
#[derive(Clone, Copy)]
struct Probe(Lookup);

/// Finds one error type in a report.
type Lookup = fn(&eyre::Report) -> Option<Found>;

/// Every error type that sets an exit code; add one `Probe::of` for each module's error.
const KNOWN: &[Probe] = &[
    Probe::of::<InputError>(),
    Probe::of::<EnvironmentError>(),
    Probe::of::<GateError>(),
    Probe::of::<InstallError>(),
    Probe::of::<CommandError>(),
];

impl Probe {
    /// A probe for `E`, found anywhere in the chain, through any `wrap_err`.
    const fn of<E: Classified>() -> Self {
        Self(|report| {
            report.chain().enumerate().find_map(|(depth, error)| {
                let error = error.downcast_ref::<E>()?;
                Some(Found {
                    depth,
                    exit: error.exit(),
                    location: error.location(),
                })
            })
        })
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

    /// The outermost known error's code, through any `wrap_err`; anything else is `Other`.
    #[must_use]
    pub fn of(report: &eyre::Report) -> Self {
        Self::classify(report, KNOWN).map_or(Self::Other, |found| found.exit)
    }

    /// The outermost error any of `known` finds in the report's chain.
    fn classify(report: &eyre::Report, known: &[Probe]) -> Option<Found> {
        known
            .iter()
            .filter_map(|probe| (probe.0)(report))
            .min_by_key(|found| found.depth)
    }

    /// Prints the report, raises it for the annotation layer, and exits by its type.
    #[must_use]
    pub fn report(report: &eyre::Report) -> ExitCode {
        Self::print(report, &mut io::stderr().lock());
        Self::annotate(report, KNOWN);
        Self::of(report).code()
    }

    /// Writes the report as color-eyre prints it: the chain, advice and span trace.
    fn print(report: &eyre::Report, out: &mut impl Write) {
        writeln!(out, "{report:?}").ok();
    }

    /// Raises an error event on the annotation target, at the error's file and line.
    fn annotate(report: &eyre::Report, known: &[Probe]) {
        let location =
            Self::classify(report, known).and_then(|found| found.location);
        let file = location
            .as_ref()
            .map(|at| tracing::field::display(&at.file));
        let line = location.as_ref().map(|at| at.line.0);
        let col = location.as_ref().map(|at| at.column.0);
        tracing::error!(target: ANNOTATION_TARGET, file, line, col, "{report:#}");
    }
}

#[cfg(test)]
mod tests;
