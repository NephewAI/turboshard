//! A fixed fleet, what its token sees, and how many runners that frees.

use std::time::Duration;

use bolero_generator::{TypeGenerator, produce};
use turboshard_plan::{RunnerConnection, RunnerJobState};

use crate::commands::plan::tests::support::{
    FleetPlace, FleetServing, ListedRunner, RunnerLabel,
};

/// What GitHub answers a token's probe with.
#[derive(Debug, Clone, TypeGenerator)]
pub(super) enum FleetReply {
    /// A list of runners.
    Runners(
        #[generator(produce::<Vec<_>>().with().len(0usize..=4))]
        Vec<ListedRunner>,
    ),
    /// This many runners, every one online, idle and labelled.
    Idle(#[generator(1..5u8)] u8),
    /// A refusal.
    Refused,
    /// An answer after the probe gave up.
    Slow,
}

impl FleetReply {
    /// The runners the answer lists, when it lists any.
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

    /// What the mock serves.
    pub(super) fn to_served(&self) -> FleetServing {
        self.read_listing().map_or_else(
            || match self {
                Self::Slow => FleetServing::After(Duration::from_millis(1500)),
                _ => FleetServing::Refused,
            },
            FleetServing::Runners,
        )
    }

    /// The free runners of a pool leaving `reserve`: online, idle, labelled.
    pub(super) fn count_free_slots(&self, reserve: u16) -> u16 {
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

/// Which token a pool probes with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(super) enum FleetCredential {
    /// The run's, because the pool names none.
    Run,
    /// The pool's own, from its `token-env`.
    Own,
    /// The run's, because the pool's `token-env` is unset.
    Unset,
}

/// A fixed fleet.
#[derive(Debug, Clone, TypeGenerator)]
pub(super) struct TestFleet {
    /// Where its runners are listed.
    pub(super) place: FleetPlace,
    /// Its token.
    pub(super) credential: FleetCredential,
    /// What its own token sees.
    pub(super) reply: FleetReply,
    /// The free runners it leaves unclaimed.
    #[generator(0..3u16)]
    pub(super) reserve: u16,
}

impl TestFleet {
    /// The pool's config.
    pub(super) fn fleet_config(&self, index: usize) -> String {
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

    /// The reply this fleet's probe gets.
    pub(super) fn find_heard_reply<'a>(
        &'a self,
        run: &'a FleetReply,
    ) -> &'a FleetReply {
        match self.credential {
            FleetCredential::Own => &self.reply,
            FleetCredential::Run | FleetCredential::Unset => run,
        }
    }
}
