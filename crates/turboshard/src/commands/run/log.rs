//! The log of a shard run: the header, setup lines, failure lines and the
//! closing line.

mod setup_lines;

use std::io::Write;
use std::time::{Duration, Instant};

use actions_rs::log::stop_commands_to;
use turboshard_plan::MatrixEntry;

use turboshard_turbo::SummaryTask;

/// # Shard Run Log
///
/// The log of one shard run; every line is written with workflow commands
/// stopped so task output cannot inject commands.
#[derive(Debug)]
pub struct RunLog<W: Write> {
    /// The writer that receives the log lines.
    out: W,
    /// The moment the shard run began, from which elapsed times are measured.
    began: Instant,
}

/// Formats a time since the shard began, for example `12.8 s`.
pub(super) fn format_stamp(since: Duration) -> String {
    format!("{:>6.1} s", since.as_secs_f64())
}

impl<W: Write> RunLog<W> {
    /// # New Run Log
    ///
    /// Creates a log that writes to `out` and whose clock starts now.
    pub fn new(out: W) -> Self {
        Self {
            out,
            began: Instant::now(),
        }
    }

    /// Formats the time since the log began, for example `12.8 s`.
    fn render_elapsed(&self) -> String {
        format_stamp(self.began.elapsed())
    }

    /// Writes the lines as one block with commands stopped; a write error is
    /// ignored.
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

    /// # Write Log Header
    ///
    /// Writes the header line with the shard name, task count and concurrency.
    pub fn write_header(&mut self, entry: &MatrixEntry) {
        let (name, tasks) = (&entry.name, entry.tasks.len());
        let concurrency = u8::from(entry.concurrency);
        let rest = format!("highest rank first · concurrency {concurrency}");
        self.write_stopped_lines([format!(
            "turboshard run · {name} · {tasks} tasks, {rest}"
        )]);
    }

    /// # Write Failure Lines
    ///
    /// Writes one `FAIL` line per failed task with its exit code, when it has
    /// one.
    pub fn write_failed_lines(&mut self, failed: &[SummaryTask]) {
        self.write_stopped_lines(failed.iter().map(|task| {
            let exit = task
                .exit_status()
                .map_or_else(String::new, |code| format!("exit {}", code.0));
            format!("{:>8}  FAIL   {}  {exit}", "", task.task_id)
        }));
    }

    /// Writes the closing line with the failure count and a note about
    /// cancelling the run, when there is one.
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
mod log_tests;
