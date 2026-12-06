//! An event's fields that annotations use.

use std::fmt::Debug;

use tracing::field::{Field, Visit};

use super::field_name::FieldName;
use turboshard_setups::protocol::{RunAnnotation, SourceColumn, SourceLine};

/// An event's fields that annotations use.
#[derive(Debug, Default)]
pub(super) struct EventFields {
    /// The event's message.
    message: Option<String>,
    /// A heading.
    title: Option<String>,
    /// The file the event is about.
    file: Option<String>,
    /// Its line.
    line: Option<SourceLine>,
    /// Its column.
    col: Option<SourceColumn>,
    /// Its last line.
    end_line: Option<SourceLine>,
}

impl EventFields {
    /// Keeps a text field.
    fn keep_text_field(&mut self, field: &Field, text: String) {
        match field.name().parse().ok() {
            Some(FieldName::Message) => {
                self.message = Some(text);
            }
            Some(FieldName::Title) => self.title = Some(text),
            Some(FieldName::File) => self.file = Some(text),
            _ => {}
        }
    }

    /// Keeps a number field.
    fn keep_number_field(&mut self, field: &Field, number: u64) {
        let number = u32::try_from(number).unwrap_or(u32::MAX);
        match field.name().parse().ok() {
            Some(FieldName::Line) => self.line = Some(SourceLine(number)),
            Some(FieldName::Col) => self.col = Some(SourceColumn(number)),
            Some(FieldName::EndLine) => {
                self.end_line = Some(SourceLine(number));
            }
            _ => {}
        }
    }

    /// The annotation these fields make, if the event had a message.
    pub(super) fn into_annotation(self) -> Option<RunAnnotation> {
        Some(RunAnnotation {
            title: self.title,
            message: self.message?,
            file: self.file,
            line: self.line,
            col: self.col,
            end_line: self.end_line,
            end_column: None,
        })
    }
}

impl Visit for EventFields {
    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        self.keep_text_field(field, format!("{value:?}"));
    }

    fn record_str(&mut self, field: &Field, value: &str) {
        self.keep_text_field(field, value.to_owned());
    }

    fn record_u64(&mut self, field: &Field, value: u64) {
        self.keep_number_field(field, value);
    }

    fn record_i64(&mut self, field: &Field, value: i64) {
        self.keep_number_field(field, u64::try_from(value).unwrap_or_default());
    }
}
