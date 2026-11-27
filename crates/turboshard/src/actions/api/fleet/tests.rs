//! Probes against a mock: each fleet's token, its failure and its deadline.

use std::time::Duration;

use bolero::check;
use bolero_generator::TypeGenerator;

use super::{Fleet, FleetAnswer, Probe};
use crate::actions::api::tests::support::{
    self, Block, Case, Example, Failure,
};
use crate::actions::api::{Deadline, RunnerGroupName, RunnerName, Token};

/// The repository's runners, below its path.
const REPO_RUNNERS: &str = "/actions/runners";

/// An organization's runner groups, below its path.
const GROUPS: &str = "/actions/runner-groups";

/// The runners of the example's first group, below the organization's path.
const GROUP_RUNNERS: &str = "/actions/runner-groups/1/runners";

/// Which token a fleet signs in with.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Who {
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
enum Kind {
    /// An organization's runner group.
    Group,
    /// The repository's runners.
    Repo,
}

/// A fleet to probe.
#[derive(Debug, Clone, Copy, TypeGenerator)]
struct Plan {
    /// Its probe.
    kind: Kind,
    /// Its pool's token, if it names one.
    token: Option<Who>,
}

impl Plan {
    /// The fleet this plan stands for.
    fn fleet(self) -> Fleet {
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
        let case = Case::open();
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

impl Kind {
    /// Probes a fleet of this kind against servers that all fail or stall.
    async fn probe(
        self,
        stall: Option<Duration>,
    ) -> Result<FleetAnswer, Failure> {
        let case = Case::open();
        let body = Example::list("runners", &[Example::runner(1, "box")], 1);
        for path in [case.repo(REPO_RUNNERS), case.org(GROUPS)] {
            match stall {
                Some(wait) => {
                    let get = httpmock::Method::GET;
                    case.serve_slowly(get, &path, wait, body.clone()).await;
                }
                None => {
                    case.refuse(httpmock::Method::GET, &path, 500).await;
                }
            }
        }
        let plan = Plan {
            kind: self,
            token: None,
        };
        let deadline = Deadline(Duration::from_millis(100));
        let github = case.github(support::TOKEN)?;
        let mut answers =
            github.probe_fleets([(0, plan.fleet())], deadline).await;
        Ok(answers.remove(&0).unwrap_or(FleetAnswer::Failed))
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_fleet_that_fails_is_none_free_not_an_error() {
    check!().with_type::<Kind>().for_each(|kind| {
        let answer = Block::on(kind.probe(None))?;
        assert_eq!(answer, FleetAnswer::Failed);
        Ok::<_, Failure>(())
    });
}

#[tokio::test(flavor = "multi_thread")]
async fn a_fleet_that_outruns_its_deadline_is_timed_out() {
    check!().with_type::<Kind>().exhaustive().for_each(|kind| {
        let stall = Some(Duration::from_secs(2));
        let answer = Block::on(kind.probe(stall))?;
        assert_eq!(answer, FleetAnswer::TimedOut);
        Ok::<_, Failure>(())
    });
}
