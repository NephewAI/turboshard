//! Each fleet is probed with its own token.

use std::time::Duration;

use bolero::check;
use bolero_generator::TypeGenerator;

use super::{GROUP_RUNNERS, GROUPS, REPO_RUNNERS};
use crate::github::fleet::{FleetSource, RunnerFleet};
use crate::github::github_tests::helpers::mock_github::{
    self, ApiCase, Failure, block_on_case, list_labels, make_list_answer,
    make_runner_example,
};
use secrecy::SecretString;
use turboshard_plan::ProbeResult;

/// The token that a fleet signs in with.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(super) enum TokenHolder {
    /// The run's own token, which a fleet uses when its pool names none.
    Run,
    /// The token of one pool.
    A,
    /// The token of a second pool.
    B,
}

impl TokenHolder {
    /// Lists each token that the server knows.
    const ALL: [Self; 3] = [Self::Run, Self::A, Self::B];

    /// Returns the token's text.
    fn token_text(self) -> &'static str {
        match self {
            Self::Run => mock_github::TOKEN,
            Self::A => "token-a",
            Self::B => "token-b",
        }
    }
}

/// The kind of runners that a fleet lists.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(super) enum TokenKind {
    /// The runners of an organization's runner group.
    WireGroup,
    /// The runners that are registered to the repository.
    Repo,
}

/// A generated fleet to probe.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(super) struct TokenPlan {
    /// The kind of runners that the fleet lists.
    pub(super) kind: TokenKind,
    /// The token of the fleet's pool, or `None` when the pool names none.
    pub(super) token: Option<TokenHolder>,
}

impl TokenPlan {
    /// Builds the fleet that this plan stands for.
    pub(super) fn fleet_for_plan(self) -> RunnerFleet {
        let probe = match self.kind {
            TokenKind::WireGroup => {
                FleetSource::RunnerGroup("Default".to_owned())
            }
            TokenKind::Repo => FleetSource::RepoRunners,
        };
        RunnerFleet {
            probe,
            token: self.token.map(|who| SecretString::from(who.token_text())),
        }
    }

    /// Returns the runner that a server answers with for this plan's token.
    fn expected_runner(self) -> String {
        self.token
            .unwrap_or(TokenHolder::Run)
            .token_text()
            .to_owned()
    }
}

impl TokenPlan {
    /// Serves every token its own runner, which is named after the token.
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
            case.serve_to(
                &groups,
                who.token_text(),
                mock_github::RUNNER_GROUPS,
            )
            .await;
        }
    }

    /// Probes the plans together and checks that each got the runner of its own
    /// token.
    async fn probe_all(plans: &[Self; 3]) -> Result<(), Failure> {
        let case = ApiCase::open_case()?;
        Self::serve_each_token(&case).await;
        let fleets = plans
            .iter()
            .copied()
            .map(TokenPlan::fleet_for_plan)
            .enumerate();
        let deadline = Duration::from_secs(10);
        let github = case.github_client(mock_github::TOKEN)?;
        let answers = github.probe_fleets(fleets, deadline).await;
        case.close_case().await;
        for (index, plan) in plans.iter().enumerate() {
            let named = plan.expected_runner();
            assert!(matches!(
                answers.get(&index),
                Some(ProbeResult::Runners(found))
                    if list_labels(found.clone()) == [named.clone()]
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
