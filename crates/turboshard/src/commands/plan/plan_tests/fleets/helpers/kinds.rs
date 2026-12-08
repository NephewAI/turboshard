//! The kinds of fixed fleet and token that the fleet properties generate.

use std::time::Duration;

use bolero_generator::{TypeGenerator, produce};
use turboshard_plan::{RunnerConnection, RunnerJobState};

use crate::commands::plan::plan_tests::helpers::plan_workspaces::{
    FleetPlace, FleetServing, ListedRunner, RunnerLabel,
};

/// What GitHub answers to the probe of a token.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) enum FleetReply {
    /// GitHub answers with a list of runners.
    Runners(
        #[generator(produce::<Vec<_>>().with().len(0usize..=4))]
        Vec<ListedRunner>,
    ),
    /// GitHub lists this many runners, every one online, idle and carrying the
    /// label.
    Idle(#[generator(1..5u8)] u8),
    /// GitHub refuses the probe.
    Refused,
    /// GitHub answers after the probe gave up.
    Slow,
}

impl FleetReply {
    /// Gives the runners that the answer lists, when it lists any.
    fn read_listing(&self) -> Option<Vec<ListedRunner>> {
        let free = ListedRunner {
            presence: RunnerConnection::Online,
            activity: RunnerJobState::Idle,
            tag: RunnerLabel::Carries,
        };
        match self {
            Self::Runners(listed) => Some(listed.clone()),
            Self::Idle(count) => Some(vec![free; usize::from(*count)]),
            Self::Refused | Self::Slow => None,
        }
    }

    /// Gives what the mock serves.
    pub(crate) fn to_served(&self) -> FleetServing {
        self.read_listing().map_or_else(
            || match self {
                Self::Slow => FleetServing::After(Duration::from_millis(1500)),
                _ => FleetServing::Refused,
            },
            FleetServing::Runners,
        )
    }

    /// Gives the free runners of a pool after it leaves `reserve` unclaimed; a
    /// runner is free when it is online, idle and labelled.
    pub(crate) fn count_free_slots(&self, reserve: u16) -> u16 {
        let free = |each: &&ListedRunner| {
            each.presence == RunnerConnection::Online
                && each.activity == RunnerJobState::Idle
                && each.tag == RunnerLabel::Carries
        };
        let idle = self.read_listing().map_or(0, |listed| {
            u16::try_from(listed.iter().filter(free).count()).unwrap_or(0)
        });
        idle.saturating_sub(reserve)
    }
}

/// The token that a pool probes with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(crate) enum FleetCredential {
    /// The run's own token, because the pool names none.
    Run,
    /// The pool's own token, read from its `token-env`.
    Own,
    /// The run's own token, because the pool's `token-env` variable is unset.
    Unset,
}

/// A generated fixed fleet.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct TestFleet {
    /// Where the runners of the fleet are listed.
    pub(crate) place: FleetPlace,
    /// The token that the fleet's probe uses.
    pub(crate) credential: FleetCredential,
    /// What the fleet's own token sees.
    pub(crate) reply: FleetReply,
    /// The number of free runners that the fleet leaves unclaimed.
    #[generator(0..3u16)]
    pub(crate) reserve: u16,
}

impl TestFleet {
    /// Builds the config of the fleet's pool.
    pub(crate) fn fleet_config(&self, index: usize) -> String {
        let probe = match self.place {
            FleetPlace::Repository => "repo-runners: true",
            FleetPlace::Group => "runner-group: Default",
        };
        let token = match self.credential {
            FleetCredential::Run => String::new(),
            FleetCredential::Own | FleetCredential::Unset => {
                format!("      token-env: POOL_TOKEN_{index}\n")
            }
        };
        format!(
            "  f{index}:\n    runs-on: label-{index}\n    capacity:\n      \
             {probe}\n      labels: [x]\n      reserve: {}\n{token}",
            self.reserve
        )
    }

    /// Gives the reply that this fleet's probe gets.
    pub(crate) fn find_heard_reply<'a>(
        &'a self,
        run: &'a FleetReply,
    ) -> &'a FleetReply {
        match self.credential {
            FleetCredential::Own => &self.reply,
            FleetCredential::Run | FleetCredential::Unset => run,
        }
    }
}
