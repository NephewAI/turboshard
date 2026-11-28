//! A walk over text that knows its line and column.

use std::iter::Peekable;
use std::str::CharIndices;

use crate::actions::protocol::{Column, Line};

/// A line and column, counted from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Spot {
    /// The line.
    pub(super) line: Line,
    /// The column, in characters.
    pub(super) column: Column,
}

/// A character taken from the text.
#[derive(Debug, Clone, Copy)]
pub(super) struct Taken {
    /// The character.
    pub(super) c: char,
    /// Its byte offset.
    pub(super) at: usize,
    /// Its line and column.
    pub(super) spot: Spot,
}

/// A walk over text, character by character.
pub(super) struct Cursor<'t> {
    /// The text.
    text: &'t str,
    /// The characters not yet taken.
    chars: Peekable<CharIndices<'t>>,
    /// Where the next character is.
    spot: Spot,
}

impl<'t> Cursor<'t> {
    /// A cursor at the start of `text`.
    pub(super) fn new(text: &'t str) -> Self {
        Self {
            text,
            chars: text.char_indices().peekable(),
            spot: Spot {
                line: Line(1),
                column: Column(1),
            },
        }
    }

    /// The next character, without taking it.
    pub(super) fn peek(&mut self) -> Option<char> {
        self.chars.peek().map(|&(_, c)| c)
    }

    /// Takes the next character.
    pub(super) fn take(&mut self) -> Option<Taken> {
        let (at, c) = self.chars.next()?;
        let spot = self.spot;
        self.spot = if c == '\n' {
            Spot {
                line: Line(spot.line.0.saturating_add(1)),
                column: Column(1),
            }
        } else {
            Spot {
                column: Column(spot.column.0.saturating_add(1)),
                ..spot
            }
        };
        Some(Taken { c, at, spot })
    }

    /// The text from byte offset `from` up to the next character.
    pub(super) fn since(&mut self, from: usize) -> Option<&'t str> {
        let to = self.chars.peek().map_or(self.text.len(), |&(at, _)| at);
        self.text.get(from..to)
    }
}
