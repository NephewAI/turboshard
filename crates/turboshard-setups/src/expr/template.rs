//! This module splits text at its `${{ }}` expressions.

use crate::InvalidSetupError;

/// A piece of a text, which is either plain text or the body of an expression.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TemplatePiece<'a> {
    /// Text outside any `${{ }}`.
    Plain(&'a str),
    /// The text between `${{` and `}}`.
    Expression(&'a str),
}

impl TemplatePiece<'_> {
    /// Splits `text` into its plain and expression pieces, in order.
    pub(crate) fn split_template(
        text: &str,
    ) -> Result<Vec<TemplatePiece<'_>>, InvalidSetupError> {
        let mut pieces = Vec::new();
        let mut rest = text;
        while let Some((before, after)) = rest.split_once("${{") {
            if !before.is_empty() {
                pieces.push(TemplatePiece::Plain(before));
            }
            let end = Self::find_expression_end(after).ok_or_else(|| {
                InvalidSetupError::ExprUnclosed {
                    text: String::from(text),
                }
            })?;
            let (body, tail) = after.split_at(end);
            pieces.push(TemplatePiece::Expression(body));
            rest = tail.strip_prefix("}}").unwrap_or(tail);
        }
        if !rest.is_empty() {
            pieces.push(TemplatePiece::Plain(rest));
        }
        Ok(pieces)
    }

    /// Finds where the `}}` that closes an expression starts, skipping any `}}`
    /// inside quotes.
    fn find_expression_end(text: &str) -> Option<usize> {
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

#[cfg(test)]
mod template_tests;
