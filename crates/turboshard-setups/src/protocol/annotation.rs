//! A message the runner shows on the run page.

use actions_rs::WorkflowCommand;
use actions_rs::annotation::Annotation as Placed;
use bolero_generator::TypeGenerator;

use super::error::ProtocolError;
use super::level::AnnotationLevel;
use super::property::PropertySetting;
use turboshard_config::{SourceColumn, SourceLine};

/// A message the runner shows on the run page, on a file's line if it has one.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct RunAnnotation {
    /// A heading above the message.
    pub title: Option<String>,
    /// The text.
    pub message: String,
    /// The file it is about.
    pub file: Option<String>,
    /// The first line it is about.
    pub line: Option<SourceLine>,
    /// The first column it is about.
    pub col: Option<SourceColumn>,
    /// The last line it is about.
    pub end_line: Option<SourceLine>,
    /// The last column it is about, which `actions-rs` writes with a column.
    pub end_column: Option<SourceColumn>,
}

impl RunAnnotation {
    /// An annotation with a message and nothing else.
    #[must_use]
    pub const fn new(message: String) -> Self {
        Self {
            title: None,
            message,
            file: None,
            line: None,
            col: None,
            end_line: None,
            end_column: None,
        }
    }

    /// The same annotation under a heading.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_setups::protocol::RunAnnotation;
    ///
    /// let annotation = RunAnnotation::new(String::from("bad"))
    ///     .with_title(String::from("lint"));
    /// assert_eq!(annotation.title.as_deref(), Some("lint"));
    /// ```
    #[must_use]
    pub fn with_title(mut self, title: String) -> Self {
        self.title = Some(title);
        self
    }

    /// An annotation of a message and the `name=value,..` properties.
    pub(super) fn read_annotation(
        message: String,
        properties: &str,
    ) -> Result<Self, ProtocolError> {
        let mut pairs = properties.split(',').filter(|pair| !pair.is_empty());
        pairs.try_fold(Self::new(message), |annotation, pair| {
            pair.parse().map(|setting| annotation.with_setting(setting))
        })
    }

    /// The annotation with one property set.
    fn with_setting(mut self, setting: PropertySetting) -> Self {
        match setting {
            PropertySetting::Title(title) => self.title = Some(title),
            PropertySetting::File(file) => self.file = Some(file),
            PropertySetting::Line(line) => self.line = Some(line),
            PropertySetting::Col(col) => self.col = Some(col),
            PropertySetting::EndLine(line) => self.end_line = Some(line),
            PropertySetting::EndColumn(col) => self.end_column = Some(col),
        }
        self
    }

    /// The command `actions-rs` writes for this annotation at a level.
    #[must_use]
    pub fn to_command(&self, level: AnnotationLevel) -> WorkflowCommand {
        let placed = self
            .title
            .iter()
            .fold(Placed::new(), |placed, title| placed.title(title.clone()));
        let placed = self
            .file
            .iter()
            .fold(placed, |placed, file| placed.file(file.clone()));
        let placed = self
            .line
            .iter()
            .fold(placed, |placed, line| placed.line(line.0));
        let placed = self
            .end_line
            .iter()
            .fold(placed, |placed, line| placed.end_line(line.0));
        let placed = self
            .col
            .iter()
            .fold(placed, |placed, col| placed.col(col.0));
        let placed = self
            .end_column
            .iter()
            .fold(placed, |placed, col| placed.end_column(col.0));
        placed.command(level.to_kind(), self.message.clone())
    }
}
