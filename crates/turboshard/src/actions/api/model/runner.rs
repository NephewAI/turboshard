//! A self-hosted runner and what a probe learns of it.

use octocrab::models::actions::SelfHostedRunner;

use crate::actions::api::{RunnerLabel, RunnerName};

/// Whether a runner is connected to GitHub.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Presence {
    /// Connected, so it can take a job.
    Online,
    /// Not connected.
    Offline,
}

impl Presence {
    /// Every presence.
    const ALL: [Self; 2] = [Self::Online, Self::Offline];

    /// The word GitHub uses for it.
    fn name(self) -> &'static str {
        match self {
            Self::Online => "online",
            Self::Offline => "offline",
        }
    }
}

impl From<&str> for Presence {
    fn from(status: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|known| known.name() == status)
            .unwrap_or(Self::Offline)
    }
}

/// Whether a runner has a job.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Activity {
    /// Waiting for a job.
    Idle,
    /// Running a job.
    Busy,
}

impl From<bool> for Activity {
    fn from(busy: bool) -> Self {
        if busy { Self::Busy } else { Self::Idle }
    }
}

/// What a probe learns of one runner: whether it is free, and what it carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunnerState {
    /// Connected or not.
    pub presence: Presence,
    /// Running a job or not.
    pub activity: Activity,
    /// Every label the runner carries, the built-in ones included.
    pub labels: Vec<RunnerLabel>,
}

/// A self-hosted runner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Runner {
    /// The name it registered under.
    pub name: RunnerName,
    /// Whether it is free, and its labels.
    pub state: RunnerState,
}

impl From<SelfHostedRunner> for Runner {
    fn from(runner: SelfHostedRunner) -> Self {
        let presence = Presence::from(runner.status.as_str());
        Self {
            name: RunnerName(runner.name),
            state: RunnerState {
                presence,
                activity: Activity::from(runner.busy),
                labels: runner
                    .labels
                    .into_iter()
                    .map(|label| RunnerLabel(label.name))
                    .collect(),
            },
        }
    }
}
