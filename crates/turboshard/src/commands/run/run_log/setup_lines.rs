//! The log's lines about setups.

use std::collections::BTreeSet;
use std::io::Write;
use std::time::Duration;

use turboshard_plan::CapName;

use super::{RunLog, format_stamp};
use turboshard_setups::{PostOutcome, SetupTiming};

/// Capabilities, comma-separated.
fn join_capabilities<'a>(names: impl Iterator<Item = &'a CapName>) -> String {
    names
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

impl<W: Write> RunLog<W> {
    /// The setups the shard starts, when it starts any.
    pub fn add_started_lines(&mut self, on: &BTreeSet<CapName>) {
        if on.is_empty() {
            return;
        }
        let (at, names) = (self.render_elapsed(), join_capabilities(on.iter()));
        self.write_stopped_lines([format!("{at}  setup  {names}")]);
    }

    /// When each setup was ready, in order.
    pub fn add_ready_lines(&mut self, timings: &[SetupTiming]) {
        let mut sorted: Vec<&SetupTiming> = timings.iter().collect();
        sorted.sort_by_key(|timing| (timing.ready, &timing.capability));
        self.write_stopped_lines(sorted.into_iter().map(|timing| {
            let at = format_stamp(Duration::from_millis(timing.ready.0));
            format!("{at}  ready  {}", timing.capability)
        }));
    }

    /// The post steps that ran, by capability.
    pub fn add_post_lines(&mut self, posts: &[PostOutcome]) {
        if posts.is_empty() {
            return;
        }
        let names =
            join_capabilities(posts.iter().map(|post| &post.capability));
        let at = self.render_elapsed();
        self.write_stopped_lines([format!("{at}  post   {names}")]);
    }
}
