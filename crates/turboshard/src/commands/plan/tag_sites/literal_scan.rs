//! The string literals of a JSONC file, and where each sits.

use std::convert::Infallible;
use std::str::FromStr;

use super::text_cursor::{TakenChar, TextCursor};
use miette::SourceSpan;

/// An object key, as the tag lookup tells them apart.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum LiteralKey {
    /// The `tasks` table.
    Tasks,
    /// A `tags` array.
    Tags,
    /// Any other key, by its text.
    Other(String),
}

impl FromStr for LiteralKey {
    type Err = Infallible;

    fn from_str(text: &str) -> Result<Self, Infallible> {
        Ok(match text {
            "tasks" => Self::Tasks,
            "tags" => Self::Tags,
            other => Self::Other(other.to_owned()),
        })
    }
}

/// A string literal's quoted text, where it starts, and the keys round it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct DocumentLiteral<'t> {
    /// The text with its quotes.
    pub(super) quoted: &'t str,
    /// Where the literal is, from its opening quote to its closing one.
    pub(super) at: SourceSpan,
    /// The object keys the literal is under, outermost first.
    pub(super) keys: Vec<LiteralKey>,
}

/// What a bracket of the document holds.
struct BracketFrame {
    /// Whether this is an object, not an array.
    object: bool,
    /// The key whose value is being read, once read.
    key: Option<LiteralKey>,
}

/// A scan for the string literals of a JSONC document.
pub(super) struct LiteralScan<'t> {
    /// The text being walked.
    cursor: TextCursor<'t>,
    /// The brackets round the cursor.
    frames: Vec<BracketFrame>,
    /// The literals found so far.
    found: Vec<DocumentLiteral<'t>>,
}

impl<'t> LiteralScan<'t> {
    /// Every value literal of `text`, skipping comments and object keys.
    pub(super) fn scan_value_literals(
        text: &'t str,
    ) -> Vec<DocumentLiteral<'t>> {
        let mut scan = Self {
            cursor: TextCursor::new(text),
            frames: Vec::new(),
            found: Vec::new(),
        };
        while let Some(taken) = scan.cursor.take_char() {
            scan.react_to_character(taken);
        }
        scan.found
    }

    /// Reacts to one character of the document.
    fn react_to_character(&mut self, taken: TakenChar) {
        match taken.c {
            '"' => self.read_string_literal(taken),
            '/' => self.skip_comment(),
            '{' | '[' => self.frames.push(BracketFrame {
                object: taken.c == '{',
                key: None,
            }),
            '}' | ']' => {
                self.frames.pop();
            }
            ',' => {
                if let Some(frame) = self.frames.last_mut() {
                    frame.key = None;
                }
            }
            _ => {}
        }
    }

    /// Reads a string from its opening quote.
    fn read_string_literal(&mut self, quote: TakenChar) {
        let mut escaped = false;
        while let Some(next) = self.cursor.take_char() {
            if next.c == '"' && !escaped {
                break;
            }
            escaped = next.c == '\\' && !escaped;
        }
        if let Some(quoted) = self.cursor.take_text_since(quote.at) {
            self.file_quoted_string(quoted, (quote.at, quoted.len()).into());
        }
    }

    /// Files a string as the current object's key or as a value.
    fn file_quoted_string(&mut self, quoted: &'t str, at: SourceSpan) {
        match self.frames.last_mut() {
            Some(frame) if frame.object && frame.key.is_none() => {
                let inner = quoted.strip_prefix('"');
                frame.key = inner
                    .and_then(|rest| rest.strip_suffix('"'))
                    .and_then(|text| text.parse::<LiteralKey>().ok());
            }
            _ => {
                let keys =
                    self.frames.iter().filter_map(|f| f.key.clone()).collect();
                self.found.push(DocumentLiteral { quoted, at, keys });
            }
        }
    }

    /// Skips a comment, when a `/` starts one.
    fn skip_comment(&mut self) {
        match self.cursor.peek_char() {
            Some('/') => {
                while self
                    .cursor
                    .take_char()
                    .is_some_and(|taken| taken.c != '\n')
                {}
            }
            Some('*') => {
                self.cursor.take_char();
                let mut last = ' ';
                while let Some(taken) = self.cursor.take_char() {
                    if last == '*' && taken.c == '/' {
                        break;
                    }
                    last = taken.c;
                }
            }
            _ => {}
        }
    }
}
