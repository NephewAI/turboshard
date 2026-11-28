//! The headers every request carries, and a connection that drops.

use bolero::check;
use bolero_generator::TypeGenerator;

use super::PATIENT;
use super::support::{self, Block, Case, Failure, Raw};
use crate::actions::api::refused::Refused;
use crate::actions::api::{GitHubError, RunId, Token};

/// A request, as far as its headers go.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Verb {
    /// A GET.
    Get,
    /// A POST.
    Post,
}

impl Verb {
    /// Sends the request and checks each header went once, with our agent.
    async fn check(self) -> Result<(), Failure> {
        let case = Case::open()?;
        let github = Raw::github(&case)?;
        match self {
            Self::Get => drop(github.workflow_run(RunId(1), PATIENT).await?),
            Self::Post => github.cancel_run(RunId(1), PATIENT).await?,
        }
        let seen = Raw::seen(&case);
        assert_eq!(seen.len(), 1);
        let agent = concat!("turboshard/", env!("CARGO_PKG_VERSION"));
        for sent in seen {
            assert_eq!(sent.count("user-agent"), 1);
            assert_eq!(sent.count("x-github-api-version"), 1);
            assert_eq!(sent.agents, [agent]);
        }
        Ok(())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn each_request_carries_one_user_agent_and_one_api_version() {
    check!()
        .with_type::<Verb>()
        .exhaustive()
        .for_each(|verb| Block::on(verb.check()));
}

/// Something that goes wrong before or while a request is on the wire.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Fault {
    /// A token that is not a valid header value.
    BadToken,
    /// A request target that is not a URI.
    BadUri,
    /// A server that closes the connection without answering.
    Dropped,
}

impl Fault {
    /// Makes the request fail this way and reads what octocrab reports.
    async fn error(self) -> Result<Refused, Failure> {
        let (owner, token) = match self {
            Self::BadToken => ("case", "bad\ntoken"),
            Self::BadUri => ("case", support::TOKEN),
            Self::Dropped => ("drop", support::TOKEN),
        };
        let case = Case::named(owner)?;
        let github = Raw::github(&case)?.with_token(Token(token.into()))?;
        let target = match self {
            Self::BadUri => "http://[".to_owned(),
            _ => case.repo("/actions/runs/1"),
        };
        let answer = github.octo._get(target).await;
        let error = answer.err().ok_or_else(|| {
            Failure::Setup("the request succeeded".to_owned())
        })?;
        Ok(Refused::of(error, &github.reach))
    }

    /// Checks only a lost connection is worth trying again.
    async fn check(self) -> Result<(), Failure> {
        let retried = self.error().await?.transient;
        assert_eq!(retried, matches!(self, Self::Dropped));
        Ok(())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn only_a_lost_connection_is_a_transient_octocrab_error() {
    check!()
        .with_type::<Fault>()
        .exhaustive()
        .for_each(|fault| Block::on(fault.check()));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_dropped_connection_is_tried_three_times() {
    check!().with_type::<Verb>().exhaustive().for_each(|verb| {
        let case = Case::named("drop")?;
        let github = Raw::github(&case)?;
        let failed = Block::on(async {
            match verb {
                Verb::Get => github.workflow_run(RunId(1), PATIENT).await.err(),
                Verb::Post => github.cancel_run(RunId(1), PATIENT).await.err(),
            }
        });
        assert!(matches!(failed, Some(GitHubError::Client(_))));
        assert_eq!(Raw::seen(&case).len(), 3);
        Ok::<_, Failure>(())
    });
}
