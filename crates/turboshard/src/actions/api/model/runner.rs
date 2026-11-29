//! A self-hosted runner and what a probe learns of it.

use octocrab::models::actions::SelfHostedRunner;

/// Whether a runner is connected to GitHub.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunnerPresence {
    /// Connected, so it can take a job.
    Online,
    /// Not connected.
    Offline,
}

impl RunnerPresence {
    /// Every presence.
    const ALL: [Self; 2] = [Self::Online, Self::Offline];

    /// The word GitHub uses for it.
    fn github_word(self) -> &'static str {
        match self {
            Self::Online => "online",
            Self::Offline => "offline",
        }
    }
}

impl From<&str> for RunnerPresence {
    fn from(status: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|known| known.github_word() == status)
            .unwrap_or(Self::Offline)
    }
}

/// Whether a runner has a job.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunnerActivity {
    /// Waiting for a job.
    Idle,
    /// Running a job.
    Busy,
}

impl From<bool> for RunnerActivity {
    fn from(busy: bool) -> Self {
        if busy { Self::Busy } else { Self::Idle }
    }
}

/// What a probe learns of one runner: whether it is free, and what it carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunnerState {
    /// Connected or not.
    pub presence: RunnerPresence,
    /// Running a job or not.
    pub activity: RunnerActivity,
    /// Every label the runner carries, the built-in ones included.
    pub labels: Vec<String>,
}

/// A self-hosted runner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunnerRecord {
    /// The name it registered under.
    pub name: String,
    /// Whether it is free, and its labels.
    pub state: RunnerState,
}

impl From<SelfHostedRunner> for RunnerRecord {
    fn from(runner: SelfHostedRunner) -> Self {
        let presence = RunnerPresence::from(runner.status.as_str());
        Self {
            name: runner.name,
            state: RunnerState {
                presence,
                activity: RunnerActivity::from(runner.busy),
                labels: runner
                    .labels
                    .into_iter()
                    .map(|label| label.name)
                    .collect(),
            },
        }
    }
}
