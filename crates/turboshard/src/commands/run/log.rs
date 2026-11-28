//! The run's log: the header, setups, failures and the end.

mod cancelling;
mod elapsed;
mod failures;
mod names;
mod setup_lines;

use std::fmt::{self, Display};
use std::io::Write;
use std::time::Instant;

use turboshard_plan::MatrixEntry;

pub use self::cancelling::Cancelling;
pub use self::elapsed::Elapsed;
pub use self::failures::Failures;
pub use self::setup_lines::SetupLines;
use crate::logging::Defused;
use crate::turbo::summary::FailedTask;

/// The run's log, whose lines can't start a workflow command.
pub struct RunLog<W: Write> {
    /// Where lines go.
    out: Defused<W>,
    /// When the shard began.
    began: Instant,
}

impl<W: Write> fmt::Debug for RunLog<W> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RunLog").finish_non_exhaustive()
    }
}

impl<W: Write> RunLog<W> {
    /// A log on `out`, whose clock starts now.
    pub fn new(out: W) -> Self {
        Self {
            out: Defused::new(out),
            began: Instant::now(),
        }
    }

    /// Time since the log began.
    pub fn elapsed(&self) -> Elapsed {
        Elapsed(self.began.elapsed())
    }

    /// Writes one line; a log that can't be written to loses it.
    fn line(&mut self, line: &dyn Display) {
        writeln!(self.out, "{line}").ok();
    }

    /// The header: shard, task count and concurrency.
    pub fn header(&mut self, entry: &MatrixEntry) {
        let (name, tasks) = (&entry.name, entry.tasks.len());
        let concurrency = entry.concurrency.as_number();
        let rest = format!("shortest first · concurrency {concurrency}");
        self.line(&format_args!(
            "turboshard run · {name} · {tasks} tasks, {rest}"
        ));
    }

    /// One `FAIL` line per failed task.
    pub fn failed(&mut self, failed: &[FailedTask]) {
        for task in failed {
            let exit = task
                .exit
                .map_or_else(String::new, |code| format!("exit {}", code.0));
            let id = &task.task;
            self.line(&format_args!("{:>8}  FAIL   {id}  {exit}", ""));
        }
    }

    /// The last line: how many failed, and the cancel when there is one.
    pub fn finished(
        &mut self,
        failures: Failures,
        cancelling: Option<&Cancelling>,
    ) {
        let at = self.elapsed().0.as_secs_f64();
        let cancel = cancelling.map_or_else(String::new, |run| {
            format!(" · cancelling run {} ({})", run.run.0, run.event)
        });
        if failures.0 == 0 {
            self.line(&format_args!("turboshard run · done at {at:.1} s"));
        } else {
            let failed = failures.0;
            self.line(&format_args!(
                "turboshard run · {failed} failed at {at:.1} s{cancel}"
            ));
        }
    }
}

#[cfg(test)]
mod tests;
