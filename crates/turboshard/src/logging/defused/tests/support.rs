//! Shared by the defused writer's properties.

use std::io::Write;

use super::super::Defused;
use crate::actions::protocol::Message;

/// What a defused writer wrote, and what the runner would read from it.
pub struct Output;

impl Output {
    /// Writes the chunks through a defused writer, then drops it.
    pub fn of(chunks: &[Message]) -> String {
        let mut out = Vec::new();
        {
            let mut defused = Defused::new(&mut out);
            for chunk in chunks {
                defused.write_all(chunk.as_ref().as_bytes()).ok();
            }
        }
        String::from_utf8_lossy(&out).into_owned()
    }

    /// How many lines the runner would read as a command: blanks trimmed, then `::`.
    pub fn commands(text: &str) -> usize {
        let lines = text.split(['\r', '\n']);
        lines
            .filter(|line| line.trim_start().starts_with("::"))
            .count()
    }
}
