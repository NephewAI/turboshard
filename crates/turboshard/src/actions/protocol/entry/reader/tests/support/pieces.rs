//! Generated files of entries.

use std::fmt::Write as _;

use bolero_generator::TypeGenerator;

use crate::actions::protocol::Message;

/// One piece of a generated file, rendered with a chosen line ending.
#[derive(Debug, Clone, TypeGenerator)]
pub enum Piece {
    /// `name=value`.
    Pair(Message, Message),
    /// `name<<delimiter`, a body and the delimiter.
    Heredoc(Message, Message, Vec<Message>),
    /// Whatever text.
    Raw(Message),
}

/// A line ending a generated file's piece uses.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub enum Ending {
    /// `\n`.
    Lf,
    /// `\r\n`.
    CrLf,
    /// Nothing, which only the last piece may get away with.
    Bare,
}

impl Ending {
    /// The text of the ending.
    const fn text(self) -> &'static str {
        match self {
            Self::Lf => "\n",
            Self::CrLf => "\r\n",
            Self::Bare => "",
        }
    }
}

impl Piece {
    /// The piece as text, each line ended by `ending`.
    fn render(&self, ending: Ending) -> String {
        let end = ending.text();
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
    pub fn file(pieces: &[(Self, Ending)]) -> String {
        pieces
            .iter()
            .map(|(piece, ending)| piece.render(*ending))
            .collect()
    }
}
