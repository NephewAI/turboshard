//! This module generates files of entries from pieces.

use std::fmt::Write as _;

use bolero_generator::TypeGenerator;

/// # File Piece
///
/// One piece of a generated file, rendered with a chosen line ending.
#[derive(Debug, Clone, TypeGenerator)]
pub enum FilePiece {
    /// A `name=value` line.
    Pair(String, String),
    /// A `name<<delimiter` line with a body and the delimiter.
    Heredoc(String, String, Vec<String>),
    /// Any text.
    Raw(String),
}

/// # Line Ending
///
/// A line ending that a piece of a generated file uses.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub enum LineEnding {
    /// A line feed.
    Lf,
    /// A carriage return and a line feed.
    CrLf,
    /// No ending, which only the last piece may have.
    Bare,
}

impl LineEnding {
    /// Returns the text of the ending.
    const fn piece_text(self) -> &'static str {
        match self {
            Self::Lf => "\n",
            Self::CrLf => "\r\n",
            Self::Bare => "",
        }
    }
}

impl FilePiece {
    /// Renders the piece as text, with each line ended by `ending`.
    fn render_with_ending(&self, ending: LineEnding) -> String {
        let end = ending.piece_text();
        match self {
            Self::Pair(name, value) => format!("{name}={value}{end}"),
            Self::Heredoc(name, delimiter, body) => {
                let mut text = format!("{name}<<{delimiter}{end}");
                for line in body {
                    write!(text, "{line}{end}").ok();
                }
                format!("{text}{delimiter}{end}")
            }
            Self::Raw(text) => format!("{text}{end}"),
        }
    }

    /// # Build File
    ///
    /// Builds the text of a file from pieces, each with its own line ending.
    pub fn build_file(pieces: &[(Self, LineEnding)]) -> String {
        pieces
            .iter()
            .map(|(piece, ending)| piece.render_with_ending(*ending))
            .collect()
    }
}
