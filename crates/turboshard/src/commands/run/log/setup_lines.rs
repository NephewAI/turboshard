//! The log's lines about setups.

use std::collections::BTreeSet;
use std::io::Write;
use std::time::Duration;

use turboshard_plan::CapName;

use super::{RunLog, stamp_of};
use turboshard_setups::{PostOutcome, SetupTiming};

/// The setup lines of a run's log.
pub struct SetupLines<'a, W: Write>(pub &'a mut RunLog<W>);

/// Capabilities, comma-separated.
fn joined<'a>(names: impl Iterator<Item = &'a CapName>) -> String {
    names
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

impl<W: Write> SetupLines<'_, W> {
    /// The setups the shard starts, when it starts any.
    pub fn started(&mut self, on: &BTreeSet<CapName>) {
        if on.is_empty() {
            return;
        }
        let (at, names) = (self.0.stamp(), joined(on.iter()));
        self.0.lines([format!("{at}  setup  {names}")]);
    }

    /// When each setup was ready, in order.
    pub fn ready(&mut self, timings: &[SetupTiming]) {
        let mut sorted: Vec<&SetupTiming> = timings.iter().collect();
        sorted.sort_by_key(|timing| (timing.ready, &timing.capability));
        self.0.lines(sorted.into_iter().map(|timing| {
            let at = stamp_of(Duration::from_millis(timing.ready.0));
            format!("{at}  ready  {}", timing.capability)
        }));
    }

    /// The post steps that ran, by capability.
    pub fn posts(&mut self, posts: &[PostOutcome]) {
        if posts.is_empty() {
            return;
        }
        let names = joined(posts.iter().map(|post| &post.capability));
        let at = self.0.stamp();
        self.0.lines([format!("{at}  post   {names}")]);
    }
}
