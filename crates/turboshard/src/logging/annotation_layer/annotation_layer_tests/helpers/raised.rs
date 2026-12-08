//! An annotation raised as an event.

use bolero_generator::TypeGenerator;

use crate::logging::logging_tests::helpers::alarm::AlarmLevel;
use turboshard_setups::protocol::RunAnnotation;

/// An annotation that the test raises as a tracing event, at error or warning
/// level.
#[derive(Debug, Clone, TypeGenerator)]
pub struct RaisedFields {
    /// The fields that the event carries.
    pub annotation: RunAnnotation,
    /// How serious the event is.
    pub alarm: AlarmLevel,
}

/// An annotation's fields in the borrowed form that tracing takes.
struct AnnotationFields<'a> {
    /// The file that the annotation points at.
    file: Option<&'a str>,
    /// The heading of the annotation.
    title: Option<&'a str>,
    /// The first line of the annotated range.
    line: Option<u32>,
    /// The first column of the annotated range.
    col: Option<u32>,
    /// The last line of the annotated range.
    end_line: Option<u32>,
    /// The message text of the annotation.
    message: &'a str,
}

impl<'a> AnnotationFields<'a> {
    /// Borrows the fields of an annotation.
    fn from_annotation(annotation: &'a RunAnnotation) -> Self {
        Self {
            file: annotation.file.as_ref().map(AsRef::as_ref),
            title: annotation.title.as_ref().map(AsRef::as_ref),
            line: annotation.line.map(|line| line.0),
            col: annotation.col.map(|col| col.0),
            end_line: annotation.end_line.map(|line| line.0),
            message: annotation.message.as_ref(),
        }
    }

    /// Raises the fields as an event at error level.
    fn raise_error(&self) {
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

    /// Raises the fields as an event at warn level.
    fn raise_warning(&self) {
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

impl RaisedFields {
    /// Raises the event on the current tracing subscriber.
    pub fn raise_on_current_subscriber(&self) {
        let carried = AnnotationFields::from_annotation(&self.annotation);
        match self.alarm {
            AlarmLevel::Error => carried.raise_error(),
            AlarmLevel::Warning => carried.raise_warning(),
        }
    }
}
