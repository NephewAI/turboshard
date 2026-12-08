//! Test code that runs a shard as a GitHub runner would, with the GitHub mock
//! behind it.

use bolero_generator::TypeGenerator;

use super::WorkspaceClone;
use crate::commands::commands_tests::command_cases::mock::MockCase;

/// The variables of the runner's step.
pub(super) type StepVariables = Vec<(String, String)>;

/// The event that the run is for; the config lists some events in
/// `cancel-on-failure`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(crate) enum RunEvent {
    /// A pull request, which the config lists.
    Listed,
    /// A push, which the config does not list.
    Unlisted,
}

/// What GitHub answers to a cancel request.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) enum CancelAnswer {
    /// GitHub accepts the cancel request.
    Accepted,
    /// GitHub refuses the cancel request.
    Refused,
    /// The run was already finished.
    Done,
}

/// A case's run on GitHub.
#[derive(Debug, Clone, Copy)]
pub(super) struct GitHubRun(pub(super) MockCase);

impl RunEvent {
    /// The name of the event.
    pub(super) const fn event_name(self) -> &'static str {
        match self {
            Self::Listed => "pull_request",
            Self::Unlisted => "push",
        }
    }
}

impl CancelAnswer {
    /// Gives the HTTP status that the mock answers with.
    pub(super) const fn http_status(self) -> u16 {
        match self {
            Self::Accepted => 202,
            Self::Refused => 403,
            Self::Done => 409,
        }
    }
}

impl GitHubRun {
    /// The number of the run.
    pub(super) fn run_number(self) -> u64 {
        u64::try_from(self.0.0)
            .unwrap_or_default()
            .saturating_add(1000)
    }

    /// Builds the variables of the run's identity and event.
    fn identity_variables(
        self,
        event: RunEvent,
    ) -> Vec<(&'static str, String)> {
        vec![
            ("GITHUB_ACTIONS", "true".to_owned()),
            ("GITHUB_REPOSITORY", self.0.repository_name()),
            ("GITHUB_API_URL", MockCase::github_mock().base_url()),
            ("GITHUB_SERVER_URL", "https://github.com".to_owned()),
            ("GITHUB_RUN_ID", self.run_number().to_string()),
            ("GITHUB_RUN_ATTEMPT", "1".to_owned()),
            (
                "GITHUB_WORKFLOW_REF",
                "o/r/.github/workflows/ci.yml@main".to_owned(),
            ),
            ("GITHUB_EVENT_NAME", event.event_name().to_owned()),
            ("GITHUB_SHA", "d4f8ba57".to_owned()),
            ("GITHUB_REF", "refs/heads/main".to_owned()),
            ("GITHUB_REF_NAME", "main".to_owned()),
            ("RUNNER_OS", "Linux".to_owned()),
            ("RUNNER_ARCH", "X64".to_owned()),
            ("INPUT_GITHUB-TOKEN", "run-token".to_owned()),
        ]
    }

    /// Builds the variables of the runner's files, beside the checkout.
    fn file_variables(
        checkout: &WorkspaceClone,
    ) -> Vec<(&'static str, String)> {
        let file = |name: &str| {
            checkout
                .clone_root()
                .with_file_name(name)
                .display()
                .to_string()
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

    /// Builds the variables of a GitHub runner's step in the checkout.
    pub(super) fn runner_variables(
        self,
        checkout: &WorkspaceClone,
        event: RunEvent,
    ) -> StepVariables {
        let pairs = self.identity_variables(event).into_iter();
        let pairs = pairs.chain(Self::file_variables(checkout));
        let pair = |(name, value): (&str, String)| (String::from(name), value);
        pairs.map(pair).collect()
    }
}
