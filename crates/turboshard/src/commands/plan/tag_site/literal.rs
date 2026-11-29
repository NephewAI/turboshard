//! The string literals of a JSONC file, and where each sits.

use std::convert::Infallible;
use std::str::FromStr;

use super::cursor::{Cursor, Taken};
use turboshard_config::SourceOffset;

/// An object key, as the tag lookup tells them apart.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Key {
    /// The `tasks` table.
    Tasks,
    /// A `tags` array.
    Tags,
    /// Any other key, by its text.
    Other(String),
}

impl FromStr for Key {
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
pub(super) struct Literal<'t> {
    /// The text with its quotes.
    pub(super) quoted: &'t str,
    /// Where the opening quote is.
    pub(super) at: SourceOffset,
    /// The object keys the literal is under, outermost first.
    pub(super) keys: Vec<Key>,
}

/// What a bracket of the document holds.
struct Frame {
    /// Whether this is an object, not an array.
    object: bool,
    /// The key whose value is being read, once read.
    key: Option<Key>,
}

/// A scan for the string literals of a JSONC document.
pub(super) struct Literals<'t> {
    /// The text being walked.
    cursor: Cursor<'t>,
    /// The brackets round the cursor.
    frames: Vec<Frame>,
    /// The literals found so far.
    found: Vec<Literal<'t>>,
}

impl<'t> Literals<'t> {
    /// Every value literal of `text`, skipping comments and object keys.
    pub(super) fn of(text: &'t str) -> Vec<Literal<'t>> {
        let mut scan = Self {
            cursor: Cursor::new(text),
            frames: Vec::new(),
            found: Vec::new(),
        };
        while let Some(taken) = scan.cursor.take() {
            scan.step(taken);
        }
        scan.found
    }

    /// Reacts to one character of the document.
    fn step(&mut self, taken: Taken) {
        match taken.c {
            '"' => self.string(taken),
            '/' => self.comment(),
            '{' | '[' => self.frames.push(Frame {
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
    fn string(&mut self, quote: Taken) {
        let mut escaped = false;
        while let Some(next) = self.cursor.take() {
            if next.c == '"' && !escaped {
                break;
            }
            escaped = next.c == '\\' && !escaped;
        }
        if let Some(quoted) = self.cursor.since(quote.at) {
            self.record(quoted, SourceOffset(quote.at));
        }
    }

    /// Files a string as the current object's key or as a value.
    fn record(&mut self, quoted: &'t str, at: SourceOffset) {
        match self.frames.last_mut() {
            Some(frame) if frame.object && frame.key.is_none() => {
                let inner = quoted.strip_prefix('"');
                frame.key = inner
                    .and_then(|rest| rest.strip_suffix('"'))
                    .and_then(|text| text.parse::<Key>().ok());
            }
            _ => {
                let keys =
                    self.frames.iter().filter_map(|f| f.key.clone()).collect();
                self.found.push(Literal { quoted, at, keys });
            }
        }
    }

    /// Skips a comment, when a `/` starts one.
    fn comment(&mut self) {
        match self.cursor.peek() {
            Some('/') => {
                while self.cursor.take().is_some_and(|taken| taken.c != '\n') {}
            }
            Some('*') => {
                self.cursor.take();
                let mut last = ' ';
                while let Some(taken) = self.cursor.take() {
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
