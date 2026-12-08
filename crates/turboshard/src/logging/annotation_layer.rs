//! The tracing layer that turns warning, error and notice events into workflow
//! commands.

use tracing::{Event, Level as TracingLevel, Subscriber};
use tracing_subscriber::Layer;
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::layer::Context;

use super::event_fields::EventFields;
use turboshard_setups::protocol::AnnotationLevel;

/// # Annotation Layer
///
/// A tracing layer that writes each error, warning and info event that carries
/// a message as a GitHub workflow command, which GitHub shows as an annotation
/// on the run.
#[derive(Debug)]
pub struct AnnotationLayer<M> {
    /// The writer factory that receives the commands, which is stderr in the
    /// action.
    out: M,
}

impl<M> AnnotationLayer<M> {
    /// # Annotation Layer Constructor
    ///
    /// Builds a layer that writes its workflow commands to `out`.
    pub const fn new(out: M) -> Self {
        Self { out }
    }
}

impl<S, M> Layer<S> for AnnotationLayer<M>
where
    S: Subscriber,
    M: for<'a> MakeWriter<'a> + 'static,
{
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
        let mut out = self.out.make_writer();
        annotation.render_command(level).issue_to(&mut out).ok();
    }
}

#[cfg(test)]
mod annotation_layer_tests;
