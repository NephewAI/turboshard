//! Setups cancelled while the one they wait for is still running.

use std::io;

use super::pick::Pick;
use super::repo::Repo;
use crate::actions::setups::{Setup, ShardStatus};
use crate::readiness::Readiness;

/// A slow setup, and two that wait for it in turn.
pub(in super::super) struct Cancelled(&'static str);

impl Cancelled {
    /// The setup picked of the three to wait for, wrapping.
    pub(in super::super) fn new(pick: usize) -> Self {
        let names = ["slow", "next", "last"];
        let at = pick.checked_rem(names.len()).unwrap_or(0);
        Self(names.get(at).copied().unwrap_or("slow"))
    }

    /// Cancels the shard at once; what waited for the slow setup stops.
    pub(in super::super) async fn run(&self) -> io::Result<()> {
        let repo = Repo::new()?;
        let slow = "- shell: bash\n  run: sleep 1\n";
        let quick = "- shell: bash\n  run: true\n";
        let setups = vec![
            Setup::steps("slow", slow),
            Setup::steps("next", quick).after(&["slow"]),
            Setup::steps("last", quick).after(&["next"]),
        ];
        let running = repo.start(setups, &[self.0])?;
        let outcomes = running.finish(ShardStatus::Cancelled).await;
        assert!(outcomes.is_empty());
        let failed = running.wait(&Pick::caps(&[self.0])).await.err();
        let reason = failed.map(|f| (f.capability.to_string(), f.reason));
        let (cap, reason) = reason.ok_or_else(|| io::Error::other("ready"))?;
        assert_eq!(cap, self.0);
        assert!(reason.to_string().contains("stopped without finishing"));
        Ok(())
    }
}
