//! The log's lines about setups.

use std::collections::BTreeSet;
use std::io::Write;
use std::time::Duration;

use turboshard_plan::CapName;

use super::names::Names;
use super::{Elapsed, RunLog};
use crate::actions::setups::{PostOutcome, Timing};

/// The setup lines of a run's log.
pub struct SetupLines<'a, W: Write>(pub &'a mut RunLog<W>);

impl<W: Write> SetupLines<'_, W> {
    /// The setups the shard starts, when it starts any.
    pub fn started(&mut self, on: &BTreeSet<CapName>) {
        if on.is_empty() {
            return;
        }
        let names = Names(on.iter().collect());
        let at = self.0.elapsed();
        self.0.line(&format_args!("{at}  setup  {names}"));
    }

    /// When each setup was ready, in order.
    pub fn ready(&mut self, timings: &[Timing]) {
        let mut sorted: Vec<&Timing> = timings.iter().collect();
        sorted.sort_by_key(|timing| (timing.ready, &timing.capability));
        for timing in sorted {
            let at = Elapsed(Duration::from_millis(timing.ready.0));
            let name = &timing.capability;
            self.0.line(&format_args!("{at}  ready  {name}"));
        }
    }

    /// The post steps that ran, by capability.
    pub fn posts(&mut self, posts: &[PostOutcome]) {
        if posts.is_empty() {
            return;
        }
        let names = Names(posts.iter().map(|post| &post.capability).collect());
        let at = self.0.elapsed();
        self.0.line(&format_args!("{at}  post   {names}"));
    }
}
