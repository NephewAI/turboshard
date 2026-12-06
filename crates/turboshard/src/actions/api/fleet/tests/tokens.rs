//! Each fleet is probed with its own token.

use std::time::Duration;

use bolero::check;
use bolero_generator::TypeGenerator;

use super::{GROUP_RUNNERS, GROUPS, REPO_RUNNERS};
use crate::actions::api::fleet::{FleetAnswer, FleetSource, RunnerFleet};
use crate::actions::api::tests::support::{
    self, ApiCase, Failure, block_on_case, make_list_answer,
    make_runner_example,
};
use crate::actions::api::{ApiToken, CallDeadline};

/// Which token a fleet signs in with.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(super) enum TokenHolder {
    /// The run's own token, because the pool names none.
    Run,
    /// A pool's token.
    A,
    /// Another pool's token.
    B,
}

impl TokenHolder {
    /// Each token the server knows.
    const ALL: [Self; 3] = [Self::Run, Self::A, Self::B];

    /// The token's text.
    fn token_text(self) -> &'static str {
        match self {
            Self::Run => support::TOKEN,
            Self::A => "token-a",
            Self::B => "token-b",
        }
    }
}

/// What kind of runners a fleet lists.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(super) enum TokenKind {
    /// An organization's runner group.
    WireGroup,
    /// The repository's runners.
    Repo,
}

/// A fleet to probe.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(super) struct TokenPlan {
    /// Its probe.
    pub(super) kind: TokenKind,
    /// Its pool's token, if it names one.
    pub(super) token: Option<TokenHolder>,
}

impl TokenPlan {
    /// The fleet this plan stands for.
    pub(super) fn fleet_for_plan(self) -> RunnerFleet {
        let probe = match self.kind {
            TokenKind::WireGroup => {
                FleetSource::RunnerGroup("Default".to_owned())
            }
            TokenKind::Repo => FleetSource::RepoRunners,
        };
        RunnerFleet {
            probe,
            token: self.token.map(|who| ApiToken(who.token_text().to_owned())),
        }
    }

    /// The runner a server answers this plan's token with.
    fn expected_runner(self) -> String {
        self.token
            .unwrap_or(TokenHolder::Run)
            .token_text()
            .to_owned()
    }
}

impl TokenPlan {
    /// Serves every token its own runner, named after the token.
    async fn serve_each_token(case: &ApiCase) {
        for who in TokenHolder::ALL {
            let runner = make_runner_example(1, who.token_text());
            let runners = make_list_answer("runners", &[runner], 1);
            let repo = case.repo_path(REPO_RUNNERS);
            case.serve_to(&repo, who.token_text(), runners.clone())
                .await;
            let group = case.org_path(GROUP_RUNNERS);
            case.serve_to(&group, who.token_text(), runners).await;
            let groups = case.org_path(GROUPS);
            case.serve_to(&groups, who.token_text(), support::RUNNER_GROUPS)
                .await;
        }
    }

    /// Probes the plans together and checks each got its own token's runner.
    async fn probe_all(plans: &[Self; 3]) -> Result<(), Failure> {
        let case = ApiCase::open_case()?;
        Self::serve_each_token(&case).await;
        let fleets = plans
            .iter()
            .copied()
            .map(TokenPlan::fleet_for_plan)
            .enumerate();
        let deadline = CallDeadline(Duration::from_secs(10));
        let github = case.github_client(support::TOKEN)?;
        let answers = github.probe_fleets(fleets, deadline).await;
        case.close_case().await;
        for (index, plan) in plans.iter().enumerate() {
            let named = plan.expected_runner();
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
        .with_type::<[TokenPlan; 3]>()
        .for_each(|plans| block_on_case(TokenPlan::probe_all(plans)));
}
