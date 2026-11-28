//! Starting a repository's setups.

use std::collections::BTreeSet;
use std::io;

use turboshard_plan::CapName;

use super::repo::Repo;
use super::scene::Scene;
use crate::actions::setups::{Contexts, Setup, SetupPlan, Setups};

impl Repo {
    /// Checks the setups and starts those `needs` names on a Linux runner.
    pub(in super::super) fn start(
        &self,
        setups: Vec<Setup>,
        needs: &[&str],
    ) -> io::Result<Setups> {
        self.start_with(setups, needs, Scene::of(self).contexts()?)
    }

    /// Checks the setups and starts those `needs` names in `contexts`.
    pub(in super::super) fn start_with(
        &self,
        setups: Vec<Setup>,
        needs: &[&str],
        contexts: Contexts,
    ) -> io::Result<Setups> {
        let plan =
            SetupPlan::check(setups, &self.work()).map_err(io::Error::other)?;
        let needs: BTreeSet<CapName> =
            needs.iter().map(|n| CapName::from(*n)).collect();
        Ok(Setups::start(&plan, &needs, contexts))
    }
}
