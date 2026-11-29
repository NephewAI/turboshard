//! A walk over text, character by character, that knows its byte offsets.

use std::iter::Peekable;
use std::str::CharIndices;

/// A character taken from the text.
#[derive(Debug, Clone, Copy)]
pub(super) struct Taken {
    /// The character.
    pub(super) c: char,
    /// Its byte offset.
    pub(super) at: usize,
}

/// A walk over text, character by character.
pub(super) struct Cursor<'t> {
    /// The text.
    text: &'t str,
    /// The characters not yet taken.
    chars: Peekable<CharIndices<'t>>,
}

impl<'t> Cursor<'t> {
    /// A cursor at the start of `text`.
    pub(super) fn new(text: &'t str) -> Self {
        Self {
            text,
            chars: text.char_indices().peekable(),
        }
    }

    /// The next character, without taking it.
    pub(super) fn peek(&mut self) -> Option<char> {
        self.chars.peek().map(|&(_, c)| c)
    }

    /// Takes the next character.
    pub(super) fn take(&mut self) -> Option<Taken> {
        self.chars.next().map(|(at, c)| Taken { c, at })
    }

    /// The text from byte offset `from` up to the next character.
    pub(super) fn since(&mut self, from: usize) -> Option<&'t str> {
        let to = self.chars.peek().map_or(self.text.len(), |&(at, _)| at);
        self.text.get(from..to)
    }
}
