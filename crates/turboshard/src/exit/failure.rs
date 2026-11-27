//! How a command fails.

use std::fmt::Display;

use super::{Classified, Exit, Location};

/// How a command fails: an exit code and a report, from a classified error.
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
