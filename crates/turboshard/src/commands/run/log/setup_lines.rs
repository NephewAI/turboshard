//! The log lines about setups: when they start, when each is ready and which
//! post steps ran.

use std::collections::BTreeSet;
use std::io::Write;

use itertools::Itertools as _;
use turboshard_plan::CapName;

use super::{RunLog, format_stamp};
use turboshard_setups::{PostOutcome, SetupTiming, SetupVerdict};

impl<W: Write> RunLog<W> {
    /// # Add Setup Started Lines
    ///
    /// Writes a line naming the setups the shard starts, and nothing when it
    /// starts none.
    pub fn add_started_lines(&mut self, on: &BTreeSet<CapName>) {
        if on.is_empty() {
            return;
        }
        let (at, names) = (self.render_elapsed(), on.iter().join(", "));
        self.write_stopped_lines([format!("{at}  setup  {names}")]);
    }

    /// # Add Setup Ended Lines
    ///
    /// Writes one line per setup with the time it ended and whether it is ready
    /// or failed, in the order they ended.
    pub fn add_ended_lines(&mut self, timings: &[SetupTiming]) {
        let mut sorted: Vec<&SetupTiming> = timings.iter().collect();
        sorted.sort_by_key(|timing| (timing.ended, &timing.capability));
        self.write_stopped_lines(sorted.into_iter().map(|timing| {
            let at = format_stamp(timing.ended);
            let label = match timing.verdict {
                SetupVerdict::Ready => "ready",
                SetupVerdict::Failed => "FAIL ",
            };
            format!("{at}  {label}  {}", timing.capability)
        }));
    }

    /// # Add Post Step Lines
    ///
    /// Writes a line naming the capabilities whose post steps ran, and nothing
    /// when none ran.
    pub fn add_post_lines(&mut self, posts: &[PostOutcome]) {
        if posts.is_empty() {
            return;
        }
        let names = posts.iter().map(|post| &post.capability).join(", ");
        let at = self.render_elapsed();
        self.write_stopped_lines([format!("{at}  post   {names}")]);
    }
}
