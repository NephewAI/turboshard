//! This module starts a repository's setups.

use std::collections::BTreeSet;
use std::io;

use turboshard_plan::CapName;

use super::scene_builder::SceneBuilder;
use super::test_repo::TestRepo;
use crate::{RunningSetups, SetupContexts, SetupPlan, SetupRecipe};

impl TestRepo {
    /// Checks the setups and starts those that `needs` names on a Linux runner.
    pub(in super::super) fn start_setups(
        &self,
        setups: Vec<SetupRecipe>,
        needs: &[&str],
    ) -> io::Result<RunningSetups> {
        self.start_setups_with(
            setups,
            needs,
            SceneBuilder::from_repo(self).build_contexts()?,
        )
    }

    /// Checks the setups and starts those that `needs` names in `contexts`.
    pub(in super::super) fn start_setups_with(
        &self,
        setups: Vec<SetupRecipe>,
        needs: &[&str],
        contexts: SetupContexts,
    ) -> io::Result<RunningSetups> {
        let plan = SetupPlan::check_setups(setups, &self.work_dir())
            .map_err(io::Error::other)?;
        let needs: BTreeSet<CapName> =
            needs.iter().map(|n| CapName::from(*n)).collect();
        let provided = BTreeSet::new();
        Ok(RunningSetups::start_needed(
            &plan, &needs, &provided, contexts,
        ))
    }
}
