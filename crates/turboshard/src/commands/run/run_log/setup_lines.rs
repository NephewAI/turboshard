//! The log's lines about setups.

use std::collections::BTreeSet;
use std::io::Write;

use itertools::Itertools as _;
use turboshard_plan::CapName;

use super::{RunLog, format_stamp};
use turboshard_setups::{PostOutcome, SetupTiming};

impl<W: Write> RunLog<W> {
    /// The setups the shard starts, when it starts any.
    pub fn add_started_lines(&mut self, on: &BTreeSet<CapName>) {
        if on.is_empty() {
            return;
        }
        let (at, names) = (self.render_elapsed(), on.iter().join(", "));
        self.write_stopped_lines([format!("{at}  setup  {names}")]);
    }

    /// When each setup was ready, in order.
    pub fn add_ready_lines(&mut self, timings: &[SetupTiming]) {
        let mut sorted: Vec<&SetupTiming> = timings.iter().collect();
        sorted.sort_by_key(|timing| (timing.ready, &timing.capability));
        self.write_stopped_lines(sorted.into_iter().map(|timing| {
            let at = format_stamp(timing.ready);
            format!("{at}  ready  {}", timing.capability)
        }));
    }

    /// The post steps that ran, by capability.
    pub fn add_post_lines(&mut self, posts: &[PostOutcome]) {
        if posts.is_empty() {
            return;
        }
        let names = posts.iter().map(|post| &post.capability).join(", ");
        let at = self.render_elapsed();
        self.write_stopped_lines([format!("{at}  post   {names}")]);
    }
}
