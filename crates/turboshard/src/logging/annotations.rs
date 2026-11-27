//! The layer that writes workflow commands.

use std::io::Write;
use std::sync::Mutex;

use tracing::{Event, Level as TracingLevel, Subscriber};
use tracing_subscriber::Layer;
use tracing_subscriber::layer::Context;

use super::fields::Fields;
use crate::actions::protocol::{Level, WorkflowCommand};

/// Writes each warning and error event as a workflow command on GitHub.
#[derive(Debug)]
pub struct Annotations<W> {
    /// Where the commands go: stdout, which the runner reads.
    out: Mutex<W>,
}

impl<W: Write> Annotations<W> {
    /// An annotation layer writing commands to `out`.
    pub const fn new(out: W) -> Self {
        Self {
            out: Mutex::new(out),
        }
    }
}

impl<S: Subscriber, W: Write + Send + 'static> Layer<S> for Annotations<W> {
    fn on_event(&self, event: &Event<'_>, _context: Context<'_, S>) {
        let level = match *event.metadata().level() {
            TracingLevel::ERROR => Level::Error,
            TracingLevel::WARN => Level::Warning,
            TracingLevel::INFO => Level::Notice,
            _ => return,
        };
        let mut fields = Fields::default();
        event.record(&mut fields);
        let Some(annotation) = fields.into_annotation() else {
            return;
        };
        let line =
            format!("{}\n", WorkflowCommand::Annotation(level, annotation));
        if let Ok(mut out) = self.out.lock() {
            out.write_all(line.as_bytes()).ok();
        }
    }
}

#[cfg(test)]
mod tests;
