//! An annotation raised as an event.

use bolero_generator::TypeGenerator;

use crate::logging::tests::alarm::Alarm;
use turboshard_setups::protocol::RunAnnotation;

/// An annotation raised as an event, at error or warning level.
#[derive(Debug, Clone, TypeGenerator)]
pub struct Raised {
    /// What the event carries.
    pub annotation: RunAnnotation,
    /// How serious it is.
    pub alarm: Alarm,
}

/// An annotation's fields as tracing takes them, borrowed.
struct Carried<'a> {
    /// The file.
    file: Option<&'a str>,
    /// The heading.
    title: Option<&'a str>,
    /// The line.
    line: Option<u32>,
    /// The column.
    col: Option<u32>,
    /// The last line.
    end_line: Option<u32>,
    /// The message.
    message: &'a str,
}

impl<'a> Carried<'a> {
    /// The fields of an annotation.
    fn of(annotation: &'a RunAnnotation) -> Self {
        Self {
            file: annotation.file.as_ref().map(AsRef::as_ref),
            title: annotation.title.as_ref().map(AsRef::as_ref),
            line: annotation.line.map(|line| line.0),
            col: annotation.col.map(|col| col.0),
            end_line: annotation.end_line.map(|line| line.0),
            message: annotation.message.as_ref(),
        }
    }

    /// Raises them at error.
    fn error(&self) {
        let Self {
            file,
            title,
            line,
            col,
            end_line,
            message,
        } = self;
        tracing::error!(file, title, line, col, end_line, "{message}");
    }

    /// Raises them at warn.
    fn warn(&self) {
        let Self {
            file,
            title,
            line,
            col,
            end_line,
            message,
        } = self;
        tracing::warn!(file, title, line, col, end_line, "{message}");
    }
}

impl Raised {
    /// Raises the event on the current subscriber.
    pub fn emit(&self) {
        let carried = Carried::of(&self.annotation);
        match self.alarm {
            Alarm::Error => carried.error(),
            Alarm::Warning => carried.warn(),
        }
    }
}
