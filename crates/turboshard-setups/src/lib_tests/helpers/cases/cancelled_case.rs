//! This module holds the case in which setups are cancelled while the setup
//! that they wait for still runs.

use std::io;

use crate::lib_tests::helpers::TestRepo;
use crate::lib_tests::helpers::repository::capability_picks::pick_caps;
use crate::{ConditionStatus, SetupRecipe};

/// A slow setup and two setups that wait for it in turn.
pub(crate) struct CancelledCase(&'static str);

impl CancelledCase {
    /// Creates the case that picks one of the three setups to wait for,
    /// wrapping around.
    pub(crate) fn new(pick: usize) -> Self {
        let names = ["slow", "next", "last"];
        let at = pick.checked_rem(names.len()).unwrap_or(0);
        Self(names.get(at).copied().unwrap_or("slow"))
    }

    /// Cancels the shard at once, which stops what waited for the slow setup.
    pub(crate) async fn run_case(&self) -> io::Result<()> {
        let repo = TestRepo::new()?;
        let slow = "- shell: bash\n  run: sleep 1\n";
        let quick = "- shell: bash\n  run: true\n";
        let setups = vec![
            SetupRecipe::from_steps_yaml("slow", slow),
            SetupRecipe::from_steps_yaml("next", quick)
                .with_waits_after(&["slow"]),
            SetupRecipe::from_steps_yaml("last", quick)
                .with_waits_after(&["next"]),
        ];
        let running = repo.start_setups(setups, &[self.0])?;
        let outcomes = running.finish_posts(ConditionStatus::Cancelled).await;
        assert!(outcomes.is_empty());
        let failed = running.wait_for(&pick_caps(&[self.0])).await.err();
        let reason = failed.map(|f| (f.capability.to_string(), f.reason));
        let (cap, reason) = reason.ok_or_else(|| io::Error::other("ready"))?;
        assert_eq!(cap, self.0);
        assert!(reason.clone().contains("stopped without finishing"));
        Ok(())
    }
}
