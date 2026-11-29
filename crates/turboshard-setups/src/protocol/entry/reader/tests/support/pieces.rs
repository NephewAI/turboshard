//! Generated files of entries.

use std::fmt::Write as _;

use bolero_generator::TypeGenerator;

/// One piece of a generated file, rendered with a chosen line ending.
#[derive(Debug, Clone, TypeGenerator)]
pub enum FilePiece {
    /// `name=value`.
    Pair(String, String),
    /// `name<<delimiter`, a body and the delimiter.
    Heredoc(String, String, Vec<String>),
    /// Whatever text.
    Raw(String),
}

/// A line ending a generated file's piece uses.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub enum LineEnding {
    /// `\n`.
    Lf,
    /// `\r\n`.
    CrLf,
    /// Nothing, which only the last piece may get away with.
    Bare,
}

impl LineEnding {
    /// The text of the ending.
    const fn piece_text(self) -> &'static str {
        match self {
            Self::Lf => "\n",
            Self::CrLf => "\r\n",
            Self::Bare => "",
        }
    }
}

impl FilePiece {
    /// The piece as text, each line ended by `ending`.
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

    /// A file of pieces.
    pub fn build_file(pieces: &[(Self, LineEnding)]) -> String {
        pieces
            .iter()
            .map(|(piece, ending)| piece.render_with_ending(*ending))
            .collect()
    }
}
