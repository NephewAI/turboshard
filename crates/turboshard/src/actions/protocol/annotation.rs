//! A message the runner shows on the run page.

use super::error::ProtocolError;
use super::escape::Escaped;
use super::position::{Column, Line};
use super::property::Setting;
use super::text::{Message, SourcePath, Title};

use bolero_generator::TypeGenerator;

/// A message the runner shows on the run page, on a file's line if it has one.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct Annotation {
    /// A heading above the message.
    pub title: Option<Title>,
    /// The text.
    pub message: Message,
    /// The file it is about.
    pub file: Option<SourcePath>,
    /// The first line it is about.
    pub line: Option<Line>,
    /// The first column it is about.
    pub col: Option<Column>,
    /// The last line it is about.
    pub end_line: Option<Line>,
}

impl Annotation {
    /// An annotation with a message and nothing else.
    #[must_use]
    pub const fn new(message: Message) -> Self {
        Self {
            title: None,
            message,
            file: None,
            line: None,
            col: None,
            end_line: None,
        }
    }

    /// The same annotation under a heading.
    #[must_use]
    pub fn titled(mut self, title: Title) -> Self {
        self.title = Some(title);
        self
    }

    /// An annotation of a message and the `name=value,..` properties.
    pub(super) fn read(
        message: Message,
        properties: &str,
    ) -> Result<Self, ProtocolError> {
        let mut pairs = properties.split(',').filter(|pair| !pair.is_empty());
        pairs.try_fold(Self::new(message), |annotation, pair| {
            pair.parse().map(|setting| annotation.with(setting))
        })
    }

    /// The annotation with one property set.
    fn with(mut self, setting: Setting) -> Self {
        match setting {
            Setting::Title(title) => self.title = Some(title),
            Setting::File(file) => self.file = Some(file),
            Setting::Line(line) => self.line = Some(line),
            Setting::Col(col) => self.col = Some(col),
            Setting::EndLine(line) => self.end_line = Some(line),
        }
        self
    }

    /// The properties as ` title=..,file=..`, or nothing when there are none.
    pub(super) fn properties(&self) -> String {
        let pairs = [
            ("title", self.title.as_ref().map(ToString::to_string)),
            ("file", self.file.as_ref().map(ToString::to_string)),
            ("line", self.line.map(|line| line.to_string())),
            ("col", self.col.map(|col| col.to_string())),
            ("endLine", self.end_line.map(|line| line.to_string())),
        ];
        let present = pairs
            .iter()
            .filter_map(|(key, value)| Some((key, value.as_ref()?)));
        let written: Vec<String> = present
            .map(|(key, value)| format!("{key}={}", Escaped::property(value)))
            .collect();
        if written.is_empty() {
            String::new()
        } else {
            format!(" {}", written.join(","))
        }
    }
}
