//! Starting a repository's setups.

use std::collections::BTreeSet;
use std::io;

use turboshard_plan::CapName;

use super::repo::Repo;
use super::scene::Scene;
use crate::{RunningSetups, SetupContexts, SetupPlan, SetupRecipe};

impl Repo {
    /// Checks the setups and starts those `needs` names on a Linux runner.
    pub(in super::super) fn start(
        &self,
        setups: Vec<SetupRecipe>,
        needs: &[&str],
    ) -> io::Result<RunningSetups> {
        self.start_with(setups, needs, Scene::of(self).contexts()?)
    }

    /// Checks the setups and starts those `needs` names in `contexts`.
    pub(in super::super) fn start_with(
        &self,
        setups: Vec<SetupRecipe>,
        needs: &[&str],
        contexts: SetupContexts,
    ) -> io::Result<RunningSetups> {
        let plan = SetupPlan::check_setups(setups, &self.work())
            .map_err(io::Error::other)?;
        let needs: BTreeSet<CapName> =
            needs.iter().map(|n| CapName::from(*n)).collect();
        Ok(RunningSetups::start_needed(&plan, &needs, contexts))
    }
}
