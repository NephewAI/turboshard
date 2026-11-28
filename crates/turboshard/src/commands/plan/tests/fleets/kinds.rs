//! A fixed fleet, what its token sees, and how many runners that frees.

use std::time::Duration;

use bolero_generator::{TypeGenerator, produce};
use turboshard_plan::{RunnerConnection, RunnerJobState};

use crate::commands::plan::tests::support::{Listed, Served, Tag, Where};

/// What GitHub answers a token's probe with.
#[derive(Debug, Clone, TypeGenerator)]
pub(super) enum Reply {
    /// A list of runners.
    Runners(
        #[generator(produce::<Vec<_>>().with().len(0usize..=4))] Vec<Listed>,
    ),
    /// This many runners, every one online, idle and labelled.
    Idle(#[generator(1..5u8)] u8),
    /// A refusal.
    Refused,
    /// An answer after the probe gave up.
    Slow,
}

impl Reply {
    /// The runners the answer lists, when it lists any.
    fn listing(&self) -> Option<Vec<Listed>> {
        let free = Listed {
            presence: RunnerConnection::Online,
            activity: RunnerJobState::Idle,
            tag: Tag::Carries,
        };
        match self {
            Self::Runners(listed) => Some(listed.clone()),
            Self::Idle(count) => Some(vec![free; usize::from(*count)]),
            Self::Refused | Self::Slow => None,
        }
    }

    /// What the mock serves.
    pub(super) fn served(&self) -> Served {
        self.listing().map_or_else(
            || match self {
                Self::Slow => Served::After(Duration::from_millis(1500)),
                _ => Served::Refused,
            },
            Served::Runners,
        )
    }

    /// The free runners of a pool leaving `reserve`: online, idle, labelled.
    pub(super) fn free(&self, reserve: u16) -> u16 {
        let free = |each: &&Listed| {
            each.presence == RunnerConnection::Online
                && each.activity == RunnerJobState::Idle
                && each.tag == Tag::Carries
        };
        let idle = self.listing().map_or(0, |listed| {
            u16::try_from(listed.iter().filter(free).count()).unwrap_or(0)
        });
        idle.saturating_sub(reserve)
    }
}

/// Which token a pool probes with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(super) enum Credential {
    /// The run's, because the pool names none.
    Run,
    /// The pool's own, from its `token-env`.
    Own,
    /// The run's, because the pool's `token-env` is unset.
    Unset,
}

/// A fixed fleet.
#[derive(Debug, Clone, TypeGenerator)]
pub(super) struct Fleet {
    /// Where its runners are listed.
    pub(super) place: Where,
    /// Its token.
    pub(super) credential: Credential,
    /// What its own token sees.
    pub(super) reply: Reply,
    /// The free runners it leaves unclaimed.
    #[generator(0..3u16)]
    pub(super) reserve: u16,
}

impl Fleet {
    /// The pool's config.
    pub(super) fn config(&self, index: usize) -> String {
        let probe = match self.place {
            Where::Repository => "repo-runners: true",
            Where::Group => "runner-group: Default",
        };
        let token = match self.credential {
            Credential::Run => String::new(),
            Credential::Own | Credential::Unset => {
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
    pub(super) fn heard<'a>(&'a self, run: &'a Reply) -> &'a Reply {
        match self.credential {
            Credential::Own => &self.reply,
            Credential::Run | Credential::Unset => run,
        }
    }
}
