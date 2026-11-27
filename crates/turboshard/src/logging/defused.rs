//! Writers that keep text from starting a workflow command.

use std::borrow::Cow;
use std::io::{self, Write};

use tracing_subscriber::fmt::MakeWriter;

/// Zero-width space, which splits a leading `::` without showing.
const SPLIT: char = '\u{200b}';

/// Whether the next byte starts a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Position {
    /// The start of a line, where `::` would be a command.
    LineStart,
    /// Past the start, where it is plain text.
    Inside,
}

/// A writer that splits a leading `::` on every line, so no text becomes a workflow command.
#[derive(Debug)]
pub struct Defused<W: Write> {
    /// Where the text goes.
    out: W,
    /// The line so far, held until it ends.
    pending: Vec<u8>,
    /// Where the next byte falls.
    position: Position,
}

/// A `MakeWriter` whose writers are defused.
#[derive(Debug, Clone, Copy)]
pub struct Defusing<M>(pub M);

impl<W: Write> Defused<W> {
    /// A defused writer over `out`.
    pub const fn new(out: W) -> Self {
        Self {
            out,
            pending: Vec::new(),
            position: Position::LineStart,
        }
    }

    /// The text with a command-looking start split, as the runner reads a line: blanks trimmed, then `::`.
    fn defuse(line: &str) -> Cow<'_, str> {
        let trimmed = line.trim_start();
        if !trimmed.starts_with("::") {
            return Cow::Borrowed(line);
        }
        let blanks = line.len().saturating_sub(trimmed.len());
        let (head, tail) = line.split_at(blanks.saturating_add(1));
        Cow::Owned(format!("{head}{SPLIT}{tail}"))
    }

    /// Writes bytes that end a line, or the start of one that was cut short.
    fn put(&mut self, bytes: &[u8]) -> io::Result<()> {
        let text = String::from_utf8_lossy(bytes);
        match self.position {
            Position::LineStart => {
                self.out.write_all(Self::defuse(&text).as_bytes())
            }
            Position::Inside => self.out.write_all(text.as_bytes()),
        }
    }

    /// Writes every complete line held; with `cut`, also the part of one, unless it is only blanks.
    fn drain(&mut self, cut: Cut) -> io::Result<()> {
        while let Some(end) = self
            .pending
            .iter()
            .position(|byte| matches!(byte, b'\n' | b'\r'))
        {
            let rest = self.pending.split_off(end.saturating_add(1));
            let line = std::mem::replace(&mut self.pending, rest);
            self.put(&line)?;
            self.position = Position::LineStart;
        }
        let held = std::mem::take(&mut self.pending);
        let blank = String::from_utf8_lossy(&held).trim_start().is_empty();
        if cut == Cut::Allowed && !blank {
            self.put(&held)?;
            self.position = Position::Inside;
        } else {
            self.pending = held;
        }
        Ok(())
    }
}

/// Whether a drain may write a line that hasn't ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cut {
    /// Hold it until it ends.
    Held,
    /// Write it now, as a flush or a drop must.
    Allowed,
}

impl<W: Write> Write for Defused<W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.pending.extend_from_slice(bytes);
        self.drain(Cut::Held)?;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.drain(Cut::Allowed)?;
        self.out.flush()
    }
}

impl<W: Write> Drop for Defused<W> {
    fn drop(&mut self) {
        self.drain(Cut::Allowed).ok();
        let blanks = std::mem::take(&mut self.pending);
        self.out.write_all(&blanks).ok();
        self.out.flush().ok();
    }
}

impl<'a, M: MakeWriter<'a>> MakeWriter<'a> for Defusing<M> {
    type Writer = Defused<M::Writer>;

    fn make_writer(&'a self) -> Self::Writer {
        Defused::new(self.0.make_writer())
    }
}

#[cfg(test)]
mod tests;
