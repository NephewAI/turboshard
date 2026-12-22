//! The finished traces on their way to the run's caller.

use std::thread::JoinHandle;

use tokio::sync::mpsc::UnboundedSender;

use crate::trace::hazard::RecordedTrace;

/// The threads that finish traces, and where they send them.
#[derive(Default)]
pub(super) struct TraceOutbox {
    /// The traces that are being finished off the scheduler's thread.
    finishing: Vec<JoinHandle<()>>,
    /// Where finished traces go; `None` once the outbox is closed.
    finished: Option<UnboundedSender<RecordedTrace>>,
}

impl TraceOutbox {
    /// Opens an outbox that sends to `finished`.
    pub(super) const fn open_outbox(
        finished: UnboundedSender<RecordedTrace>,
    ) -> Self {
        Self {
            finishing: Vec::new(),
            finished: Some(finished),
        }
    }

    /// Runs `finish` on a thread of its own and sends the trace it makes,
    /// unless the outbox is closed.
    pub(super) fn send_finished(
        &mut self,
        finish: impl FnOnce() -> RecordedTrace + Send + 'static,
    ) {
        if let Some(sink) = self.finished.clone() {
            self.finishing.push(std::thread::spawn(move || {
                sink.send(finish()).ok();
            }));
        }
    }

    /// Takes everything out, which leaves this outbox closed.
    pub(super) fn take_outbox(&mut self) -> Self {
        std::mem::take(self)
    }

    /// Waits until every trace was sent, then drops the sender.
    pub(super) async fn close_outbox(self) {
        tokio::task::spawn_blocking(move || {
            for handle in self.finishing {
                handle.join().ok();
            }
            drop(self.finished);
        })
        .await
        .ok();
    }
}
