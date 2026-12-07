//! The visitor that collects the event fields an annotation needs from a
//! tracing event.

use std::fmt::Debug;

use tracing::field::{Field, Visit};

use super::field_name::FieldName;
use turboshard_setups::protocol::{RunAnnotation, SourceColumn, SourceLine};

/// The fields of one tracing event that make up an annotation, filled in as the
/// event records them.
#[derive(Debug, Default)]
pub(super) struct EventFields {
    /// The text of the event's message field.
    message: Option<String>,
    /// The heading that GitHub shows above the annotation.
    title: Option<String>,
    /// The path of the file that the annotation points at.
    file: Option<String>,
    /// The first line of the annotated range in the file.
    line: Option<SourceLine>,
    /// The first column of the annotated range in the file.
    col: Option<SourceColumn>,
    /// The last line of the annotated range in the file.
    end_line: Option<SourceLine>,
}

impl EventFields {
    /// Stores a text field in the slot that its name selects and ignores
    /// unknown names.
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

    /// Stores a number field in the slot that its name selects, clamping values
    /// too large for a line or column.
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

    /// Builds the annotation from these fields, or returns `None` when the
    /// event had no message.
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
