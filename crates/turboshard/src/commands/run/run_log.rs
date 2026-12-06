//! The run's log: the header, setups, failures and the end.

mod setup_lines;
mod elapsed_stamp;

use std::fmt;
use std::io::Write;
use std::time::Instant;

use actions_rs::log::stop_commands_to;
use turboshard_plan::MatrixEntry;

pub use self::setup_lines::SetupLines;
pub(super) use self::elapsed_stamp::format_stamp;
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
    fn render_elapsed(&self) -> String {
        format_stamp(self.began.elapsed())
    }

    /// Writes lines as one block with commands stopped; failures are lost.
    fn write_stopped_lines(&mut self, lines: impl IntoIterator<Item = String>) {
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
    pub fn write_header(&mut self, entry: &MatrixEntry) {
        let (name, tasks) = (&entry.name, entry.tasks.len());
        let concurrency = u8::from(entry.concurrency);
        let rest = format!("shortest first · concurrency {concurrency}");
        self.write_stopped_lines([format!(
            "turboshard run · {name} · {tasks} tasks, {rest}"
        )]);
    }

    /// One `FAIL` line per failed task.
    pub fn write_failed_lines(&mut self, failed: &[SummaryTask]) {
        self.write_stopped_lines(failed.iter().map(|task| {
            let exit = task
                .exit_status()
                .map_or_else(String::new, |code| format!("exit {}", code.0));
            format!("{:>8}  FAIL   {}  {exit}", "", task.task_id)
        }));
    }

    /// The last line: how many failed, and the cancel when there is one.
    pub(super) fn write_finished_line(
        &mut self,
        failures: usize,
        cancelling: Option<&str>,
    ) {
        let at = self.began.elapsed().as_secs_f64();
        let cancel = cancelling.unwrap_or_default();
        self.write_stopped_lines([match failures {
            0 => format!("turboshard run · done at {at:.1} s"),
            _ => format!(
                "turboshard run · {failures} failed at {at:.1} s{cancel}"
            ),
        }]);
    }
}

#[cfg(test)]
mod tests;
