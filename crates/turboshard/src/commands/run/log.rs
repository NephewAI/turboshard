//! The run's log: the header, setups, failures and the end.

mod setup_lines;
mod stamp;

use std::fmt;
use std::io::Write;
use std::time::Instant;

use actions_rs::log::stop_commands_to;
use turboshard_plan::MatrixEntry;

pub use self::setup_lines::SetupLines;
pub(super) use self::stamp::stamp_of;
use turboshard_turbo::summary::SummaryTask;

/// The run's log, whose lines are written with commands stopped.
pub struct RunLog<W: Write> {
    /// Where lines go.
    out: W,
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
            out,
            began: Instant::now(),
        }
    }

    /// The time since the log began, as `12.8 s`.
    fn stamp(&self) -> String {
        stamp_of(self.began.elapsed())
    }

    /// Writes lines as one block with commands stopped; failures are lost.
    fn lines(&mut self, lines: impl IntoIterator<Item = String>) {
        stop_commands_to(&mut self.out)
            .and_then(|mut stopped| {
                lines
                    .into_iter()
                    .try_for_each(|line| writeln!(stopped, "{line}"))?;
                stopped.finish().map(|_| ())
            })
            .ok();
    }

    /// The header: shard, task count and concurrency.
    pub fn header(&mut self, entry: &MatrixEntry) {
        let (name, tasks) = (&entry.name, entry.tasks.len());
        let concurrency = entry.concurrency.as_number();
        let rest = format!("shortest first · concurrency {concurrency}");
        self.lines([format!(
            "turboshard run · {name} · {tasks} tasks, {rest}"
        )]);
    }

    /// One `FAIL` line per failed task.
    pub fn failed(&mut self, failed: &[SummaryTask]) {
        self.lines(failed.iter().map(|task| {
            let exit = task
                .exit_status()
                .map_or_else(String::new, |code| format!("exit {}", code.0));
            format!("{:>8}  FAIL   {}  {exit}", "", task.task_id)
        }));
    }

    /// The last line: how many failed, and the cancel when there is one.
    pub(super) fn finished(
        &mut self,
        failures: usize,
        cancelling: Option<&str>,
    ) {
        let at = self.began.elapsed().as_secs_f64();
        let cancel = cancelling.unwrap_or_default();
        self.lines([match failures {
            0 => format!("turboshard run · done at {at:.1} s"),
            _ => format!(
                "turboshard run · {failures} failed at {at:.1} s{cancel}"
            ),
        }]);
    }
}

#[cfg(test)]
mod tests;
