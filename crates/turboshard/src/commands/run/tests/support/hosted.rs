//! A shard run as a GitHub runner would, with the GitHub mock behind it.

use bolero_generator::TypeGenerator;

use super::Checkout;
use crate::commands::tests::support::mock::Case;
use crate::environment::{VarName, VarValue};

/// Variables of the runner's step.
pub(super) type Variables = Vec<(VarName, VarValue)>;

/// The event the run is for; the config lists some in `cancel-on-failure`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(crate) enum Event {
    /// A pull request, which the config lists.
    Listed,
    /// A push, which it doesn't.
    Unlisted,
}

/// What GitHub answers a cancel with.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) enum Answer {
    /// Accepted.
    Accepted,
    /// Refused.
    Refused,
    /// The run was already done.
    Done,
}

/// A case's run on GitHub.
#[derive(Debug, Clone, Copy)]
pub(super) struct Hosting(pub(super) Case);

impl Event {
    /// The event's name.
    pub(super) const fn name(self) -> &'static str {
        match self {
            Self::Listed => "pull_request",
            Self::Unlisted => "push",
        }
    }
}

impl Answer {
    /// The status the mock gives.
    pub(super) const fn status(self) -> u16 {
        match self {
            Self::Accepted => 202,
            Self::Refused => 403,
            Self::Done => 409,
        }
    }
}

impl Hosting {
    /// The run's number.
    pub(super) fn id(self) -> u64 {
        u64::try_from(self.0.0)
            .unwrap_or_default()
            .saturating_add(1000)
    }

    /// The variables of the run's identity and event.
    fn identity(self, event: Event) -> Vec<(&'static str, String)> {
        vec![
            ("GITHUB_ACTIONS", "true".to_owned()),
            ("GITHUB_REPOSITORY", self.0.repository()),
            ("GITHUB_API_URL", Case::github().base_url()),
            ("GITHUB_SERVER_URL", "https://github.com".to_owned()),
            ("GITHUB_RUN_ID", self.id().to_string()),
            ("GITHUB_RUN_ATTEMPT", "1".to_owned()),
            (
                "GITHUB_WORKFLOW_REF",
                "o/r/.github/workflows/ci.yml@main".to_owned(),
            ),
            ("GITHUB_EVENT_NAME", event.name().to_owned()),
            ("GITHUB_SHA", "d4f8ba57".to_owned()),
            ("GITHUB_REF", "refs/heads/main".to_owned()),
            ("GITHUB_REF_NAME", "main".to_owned()),
            ("RUNNER_OS", "Linux".to_owned()),
            ("RUNNER_ARCH", "X64".to_owned()),
            ("INPUT_GITHUB-TOKEN", "run-token".to_owned()),
        ]
    }

    /// The variables of the runner's files, beside the checkout.
    fn files(checkout: &Checkout) -> Vec<(&'static str, String)> {
        let file = |name: &str| {
            checkout.root().with_file_name(name).display().to_string()
        };
        let names = [
            ("GITHUB_EVENT_PATH", "event.json"),
            ("GITHUB_OUTPUT", "output"),
            ("GITHUB_STEP_SUMMARY", "summary"),
            ("GITHUB_ENV", "env"),
            ("GITHUB_PATH", "path"),
            ("GITHUB_STATE", "state"),
            ("RUNNER_TEMP", "runner-temp"),
            ("RUNNER_TOOL_CACHE", "tool-cache"),
        ];
        names.map(|(var, name)| (var, file(name))).to_vec()
    }

    /// The variables of a GitHub runner's step in the checkout.
    pub(super) fn variables(
        self,
        checkout: &Checkout,
        event: Event,
    ) -> Variables {
        let pairs = self.identity(event).into_iter();
        let pairs = pairs.chain(Self::files(checkout));
        let pair = |(name, value): (&str, String)| {
            (VarName::from(name), VarValue::from(value))
        };
        pairs.map(pair).collect()
    }
}
