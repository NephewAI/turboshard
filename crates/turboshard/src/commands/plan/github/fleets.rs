//! The fixed fleets of a profile, and how many runners each has free.

use std::collections::BTreeMap;
use std::time::Duration;

use turboshard_plan::{FreeFleet, FreeRunners, PoolName, ProbeResult};

use super::hub::Hub;
use crate::actions::api::fleet::{Fleet, Probe};
use crate::actions::api::{Deadline, RunnerGroupName, Token};
use crate::config::{FleetProbe, Probe as ConfigProbe};
use crate::environment::{Environment, VarName};

/// The most time one fleet probe gets.
const PROBE: Duration = Duration::from_millis(800);

/// The fixed fleets of the profile, to count free runners in.
pub(in crate::commands::plan) struct Fleets<'a> {
    /// Where the pools' tokens are.
    pub(in crate::commands::plan) environment: &'a Environment,
    /// The profile's fixed fleets.
    pub(in crate::commands::plan) probes: &'a [FleetProbe<'a>],
}

impl Fleets<'_> {
    /// Free runners per fixed fleet; a fleet that can't be asked counts none.
    pub(in crate::commands::plan) async fn free(
        &self,
        hub: Option<&Hub>,
    ) -> BTreeMap<PoolName, FreeRunners> {
        let mut answers = match hub {
            Some(hub) => {
                let asked = self
                    .probes
                    .iter()
                    .map(|each| (each.pool.clone(), self.fleet(each)));
                hub.client.probe_fleets(asked, Deadline(PROBE)).await
            }
            None => BTreeMap::new(),
        };
        self.probes
            .iter()
            .map(|each| {
                let answer = answers.remove(each.pool);
                let probed =
                    answer.map_or(ProbeResult::Failed, ProbeResult::from);
                let free = FreeFleet::count_free(
                    each.pool,
                    probed,
                    &each.capacity.labels,
                    each.capacity.reserve,
                );
                (free.pool, free.runners)
            })
            .collect()
    }

    /// What to ask for one fleet, and with which token.
    fn fleet(&self, each: &FleetProbe<'_>) -> Fleet {
        let probe = match &each.capacity.probe {
            ConfigProbe::RunnerGroup(group) => {
                Probe::RunnerGroup(RunnerGroupName(group.to_string()))
            }
            ConfigProbe::RepoRunners => Probe::RepoRunners,
        };
        let secret = each.capacity.token_env.as_ref().and_then(|name| {
            let name = VarName::from(name.to_string());
            let secret = self.environment.secret(&name);
            if secret.is_none() {
                tracing::warn!(
                    pool = %each.pool,
                    "the pool's token-env `{name}` is unset, so its probe uses \
                     github-token"
                );
            }
            secret
        });
        let token = secret.map(|secret| Token(secret.as_ref().to_owned()));
        Fleet { probe, token }
    }
}
