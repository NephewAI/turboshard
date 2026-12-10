//! This module stops the process of a cancelled step the way the runner does:
//! an interrupt, then a terminate, then a kill.

use std::io;
use std::process::ExitStatus;

use nix::sys::signal::{Signal, killpg};
use nix::unistd::Pid;
use tokio::process::Child;
use tokio_util::sync::CancellationToken;

use crate::SetupError;
use crate::contexts::StopGraces;

/// The signals that stop a process in turn, each with how long the process has
/// to exit before the next one.
/// A started process that leads its own process group.
pub(super) struct GroupLeader(pub(super) Child);

impl GroupLeader {
    /// Returns the group of the process, or `None` once it has exited.
    fn find_group(&self) -> Option<Pid> {
        let id = self.0.id().and_then(|id| i32::try_from(id).ok())?;
        Some(Pid::from_raw(id))
    }

    /// Sends the signal to every process of the group, which a process that
    /// already exited ignores.
    fn signal_group(&self, signal: Signal) {
        self.find_group()
            .into_iter()
            .for_each(|group| killpg(group, signal).unwrap_or_default());
    }

    /// Waits for the process to exit, or stops it when `cancel` fires first and
    /// fails with `Cancelled`.
    pub(super) async fn finish_unless_cancelled(
        mut self,
        cancel: &CancellationToken,
        graces: &StopGraces,
        what: &str,
    ) -> Result<ExitStatus, SetupError> {
        tokio::select! {
            status = self.finish_process() => status.map_err(
                SetupError::from_io_context(format!("run `{what}`")),
            ),
            () = cancel.cancelled() => {
                self.stop_process(graces).await.ok();
                Err(SetupError::Cancelled)
            }
        }
    }

    /// Waits for the process to exit.
    pub(super) async fn finish_process(&mut self) -> io::Result<ExitStatus> {
        self.0.wait().await
    }

    /// Interrupts the group, then terminates it, then kills it, giving the
    /// process time to exit after each, and returns how the process ended.
    pub(super) async fn stop_process(
        &mut self,
        graces: &StopGraces,
    ) -> io::Result<ExitStatus> {
        let steps = [
            (Signal::SIGINT, graces.interrupt),
            (Signal::SIGTERM, graces.terminate),
        ];
        for (signal, grace) in steps {
            self.signal_group(signal);
            if let Ok(status) =
                tokio::time::timeout(grace, self.finish_process()).await
            {
                return status;
            }
        }
        self.signal_group(Signal::SIGKILL);
        self.0.wait().await
    }
}
