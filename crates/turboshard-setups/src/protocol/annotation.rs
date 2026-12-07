//! This module holds a message that the runner shows on the run page.

use actions_rs::WorkflowCommand;
use actions_rs::annotation::Annotation as Placed;
use bolero_generator::TypeGenerator;

use super::annotation_level::AnnotationLevel;
use super::source_position::{SourceColumn, SourceLine};

/// # Run Annotation
///
/// A message that the runner shows on the run page, attached to a line of a
/// file when it has a position.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct RunAnnotation {
    /// A heading above the message.
    pub title: Option<String>,
    /// The text of the message.
    pub message: String,
    /// The path of the file that the message is about.
    pub file: Option<String>,
    /// The first line that the message is about.
    pub line: Option<SourceLine>,
    /// The first column that the message is about.
    pub col: Option<SourceColumn>,
    /// The last line that the message is about.
    pub end_line: Option<SourceLine>,
    /// The last column that the message is about. `actions-rs` writes it only
    /// together with a column.
    pub end_column: Option<SourceColumn>,
}

impl RunAnnotation {
    /// # Run Annotation Constructor
    ///
    /// Creates an annotation that has a message and nothing else.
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

    /// # Annotation Title Setter
    ///
    /// Returns the same annotation under a heading.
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

    /// # Annotation Command Renderer
    ///
    /// Renders the command that `actions-rs` writes for this annotation at a
    /// level.
    #[must_use]
    pub fn render_command(&self, level: AnnotationLevel) -> WorkflowCommand {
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
        placed.command(level.into(), self.message.clone())
    }
}
