//! Each fleet is probed with its own token.

use std::time::Duration;

use bolero::check;
use bolero_generator::TypeGenerator;

use super::{GROUP_RUNNERS, GROUPS, REPO_RUNNERS};
use crate::actions::api::fleet::{Fleet, FleetAnswer, Probe};
use crate::actions::api::tests::support::{
    self, Block, Case, Example, Failure,
};
use crate::actions::api::{Deadline, RunnerGroupName, RunnerName, Token};

/// Which token a fleet signs in with.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(super) enum Who {
    /// The run's own token, because the pool names none.
    Run,
    /// A pool's token.
    A,
    /// Another pool's token.
    B,
}

impl Who {
    /// Each token the server knows.
    const ALL: [Self; 3] = [Self::Run, Self::A, Self::B];

    /// The token's text.
    fn text(self) -> &'static str {
        match self {
            Self::Run => support::TOKEN,
            Self::A => "token-a",
            Self::B => "token-b",
        }
    }
}

/// What kind of runners a fleet lists.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(super) enum Kind {
    /// An organization's runner group.
    Group,
    /// The repository's runners.
    Repo,
}

/// A fleet to probe.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(super) struct Plan {
    /// Its probe.
    pub(super) kind: Kind,
    /// Its pool's token, if it names one.
    pub(super) token: Option<Who>,
}

impl Plan {
    /// The fleet this plan stands for.
    pub(super) fn fleet(self) -> Fleet {
        let probe = match self.kind {
            Kind::Group => {
                Probe::RunnerGroup(RunnerGroupName("Default".to_owned()))
            }
            Kind::Repo => Probe::RepoRunners,
        };
        Fleet {
            probe,
            token: self.token.map(|who| Token(who.text().to_owned())),
        }
    }

    /// The runner a server answers this plan's token with.
    fn expected(self) -> RunnerName {
        RunnerName(self.token.unwrap_or(Who::Run).text().to_owned())
    }
}

impl Plan {
    /// Serves every token its own runner, named after the token.
    async fn serve_each_token(case: &Case) {
        for who in Who::ALL {
            let runner = Example::runner(1, who.text());
            let runners = Example::list("runners", &[runner], 1);
            let repo = case.repo(REPO_RUNNERS);
            case.serve_to(&repo, who.text(), runners.clone()).await;
            let group = case.org(GROUP_RUNNERS);
            case.serve_to(&group, who.text(), runners).await;
            let groups = case.org(GROUPS);
            case.serve_to(&groups, who.text(), support::RUNNER_GROUPS)
                .await;
        }
    }

    /// Probes the plans together and checks each got its own token's runner.
    async fn probe_all(plans: &[Self; 3]) -> Result<(), Failure> {
        let case = Case::open()?;
        Self::serve_each_token(&case).await;
        let fleets = plans.iter().copied().map(Plan::fleet).enumerate();
        let deadline = Deadline(Duration::from_secs(10));
        let github = case.github(support::TOKEN)?;
        let answers = github.probe_fleets(fleets, deadline).await;
        case.close().await;
        for (index, plan) in plans.iter().enumerate() {
            let named = plan.expected();
            assert!(matches!(
                answers.get(&index),
                Some(FleetAnswer::Runners(found))
                    if found.iter().map(|runner| &runner.name).eq([&named])
            ));
        }
        Ok(())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn each_fleet_is_probed_with_its_own_token() {
    check!()
        .with_type::<[Plan; 3]>()
        .for_each(|plans| Block::on(Plan::probe_all(plans)));
}
