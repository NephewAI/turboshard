//! Splitting text at its `${{ }}` expressions.

use super::{ExprError, ExprText};

/// A piece of text: plain, or an expression's body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Piece<'a> {
    /// Text outside any `${{ }}`.
    Plain(&'a str),
    /// What lies between `${{` and `}}`.
    Expression(&'a str),
}

impl Piece<'_> {
    /// The pieces of `text` in order.
    pub(crate) fn split(text: &str) -> Result<Vec<Piece<'_>>, ExprError> {
        let mut pieces = Vec::new();
        let mut rest = text;
        while let Some((before, after)) = rest.split_once("${{") {
            if !before.is_empty() {
                pieces.push(Piece::Plain(before));
            }
            let end =
                Self::close(after).ok_or_else(|| ExprError::Unclosed {
                    text: ExprText::from(text),
                })?;
            let (body, tail) = after.split_at(end);
            pieces.push(Piece::Expression(body));
            rest = tail.strip_prefix("}}").unwrap_or(tail);
        }
        if !rest.is_empty() {
            pieces.push(Piece::Plain(rest));
        }
        Ok(pieces)
    }

    /// Where the `}}` closing an expression starts, past any quoted `}}`.
    fn close(text: &str) -> Option<usize> {
        let mut quoted = false;
        let mut chars = text.char_indices().peekable();
        while let Some((at, ch)) = chars.next() {
            if ch == '\'' {
                quoted = !quoted;
            } else if !quoted
                && ch == '}'
                && chars.peek().is_some_and(|n| n.1 == '}')
            {
                return Some(at);
            }
        }
        None
    }
}
