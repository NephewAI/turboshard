//! The layer that writes workflow commands.

use std::io::Write;
use std::sync::Mutex;

use tracing::{Event, Level as TracingLevel, Subscriber};
use tracing_subscriber::Layer;
use tracing_subscriber::layer::Context;

use super::event_fields::EventFields;
use turboshard_setups::protocol::AnnotationLevel;

/// Writes each warning and error event as a workflow command on GitHub.
#[derive(Debug)]
pub struct AnnotationLayer<W> {
    /// Where the commands go: stderr, ordered with stop-commands.
    out: Mutex<W>,
}

impl<W: Write> AnnotationLayer<W> {
    /// An annotation layer writing commands to `out`.
    pub const fn new(out: W) -> Self {
        Self {
            out: Mutex::new(out),
        }
    }
}

impl<S: Subscriber, W: Write + Send + 'static> Layer<S> for AnnotationLayer<W> {
    fn on_event(&self, event: &Event<'_>, _context: Context<'_, S>) {
        let level = match *event.metadata().level() {
            TracingLevel::ERROR => AnnotationLevel::Error,
            TracingLevel::WARN => AnnotationLevel::Warning,
            TracingLevel::INFO => AnnotationLevel::Notice,
            _ => return,
        };
        let mut fields = EventFields::default();
        event.record(&mut fields);
        let Some(annotation) = fields.into_annotation() else {
            return;
        };
        if let Ok(mut out) = self.out.lock() {
            annotation.render_command(level).issue_to(&mut *out).ok();
        }
    }
}

#[cfg(test)]
mod tests;
