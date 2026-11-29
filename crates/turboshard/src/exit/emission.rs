//! Printing a failure and raising its annotation.

use std::io::{self, Write as _};

use actions_rs::log::stop_commands_to;

use super::{Failure, Logs};
use crate::logging::{ANNOTATION_TARGET, Logging};

/// A failure on its way out, and how its annotation is raised.
pub(super) struct Emission<'a> {
    /// The failure to print and annotate.
    failure: &'a Failure,
    /// Whether a subscriber is installed to annotate.
    logs: Logs,
}

impl<'a> Emission<'a> {
    /// An emission of this failure.
    pub(super) const fn new(failure: &'a Failure, logs: Logs) -> Self {
        Self { failure, logs }
    }

    /// Prints the failure and raises it for the annotation layer.
    pub(super) fn emit(&self) {
        self.print(io::stderr().lock());
        self.annotate();
    }

    /// Writes the report as color-eyre prints it, with commands stopped.
    pub(super) fn print(&self, out: impl io::Write) {
        let report = format!("{:?}\n", self.failure.report());
        stop_commands_to(out)
            .and_then(|mut stopped| {
                stopped.write_all(report.as_bytes())?;
                stopped.finish()
            })
            .ok();
    }

    /// Raises the annotation on the installed subscriber, or a throwaway one.
    pub(super) fn annotate(&self) {
        match self.logs {
            Logs::Installed => self.raise(),
            Logs::Absent(host) => {
                let subscriber =
                    Logging::with(crate::environment::LogLevel::Warn, host)
                        .subscriber(io::sink, io::stdout());
                tracing::subscriber::with_default(subscriber, || {
                    self.raise();
                });
            }
        }
    }

    /// Raises an error event on the annotation target at the error's place.
    fn raise(&self) {
        let location = self.failure.location();
        let file = location.map(|at| tracing::field::display(&at.file));
        let line = location.map(|at| at.line.0);
        let col = location.map(|at| at.column.0);
        let report = self.failure.report();
        tracing::error!(
            target: ANNOTATION_TARGET, file, line, col, "{report:#}"
        );
    }
}
