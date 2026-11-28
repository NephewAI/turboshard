//! The choices that shape a generated turbo.json.

use bolero_generator::TypeGenerator;

/// Which kind of tag the planner refuses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(super) enum Kind {
    /// `needs:`.
    Needs,
    /// `pool:`.
    Pool,
    /// `env:`.
    Env,
}

/// Where the task's tag is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(super) enum Home {
    /// In the package's own turbo.json.
    Own,
    /// In the root's, which the package's extends.
    Root,
}

/// Text that holds the tag's literal but doesn't write the tag.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(super) enum Decoy {
    /// Nothing.
    None,
    /// A line comment.
    Line,
    /// A block comment over three lines.
    Block,
    /// A description holding the literal.
    Description,
    /// Another task's tags holding the literal.
    OtherTask,
}

/// What comes before the tag in its array.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(super) enum Lead {
    /// Nothing.
    Plain,
    /// A string with a character wider than a byte.
    Wide,
    /// A string with an escaped quote.
    Escaped,
    /// A block comment holding the literal, a slash and a star.
    Block,
    /// A line comment holding the literal, ending the line.
    Line,
}

impl Lead {
    /// The text between the array's bracket and the tag.
    pub(super) fn inline(self, literal: &str) -> String {
        match self {
            Self::Plain | Self::Line => String::new(),
            Self::Wide => "\"é\", ".to_owned(),
            Self::Escaped => "\"a\\\"b\", ".to_owned(),
            Self::Block => format!("/* a/b*c {literal} */ "),
        }
    }
}

/// Which task's tags hold the tag.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(super) enum Placed {
    /// The refused task's own.
    Task,
    /// Another task's, the one place the literal is.
    Elsewhere,
}

/// How lines end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(super) enum Ending {
    /// `\n`.
    Lf,
    /// `\r\n`.
    Crlf,
}

/// The file's extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(super) enum Extension {
    /// `turbo.json`.
    Json,
    /// `turbo.jsonc`.
    Jsonc,
}
