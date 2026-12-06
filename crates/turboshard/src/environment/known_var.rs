//! The variables turboshard reads.

use super::EnvironmentError;
use super::captured_vars::CapturedVars;
use turboshard_plan::CommaList;

/// An environment variable's name.
#[derive(Debug, Clone, Copy)]
pub(super) struct KnownVar(pub(super) &'static str);

/// Declares the variables turboshard reads, each documented with its name.
macro_rules! vars {
    ($($constant:ident = $name:literal;)*) => {
        impl KnownVar {
            /// Every variable turboshard reads.
            pub(super) const ALL: &[Self] = &[$(Self::$constant),*];

            $(
                #[doc = concat!("`", $name, "`.")]
                pub(super) const $constant: Self = Self($name);
            )*
        }
    };
}

vars! {
    ACTION_DIR = "TURBOSHARD_ACTION_DIR";
    ACTIONS = "GITHUB_ACTIONS";
    ACTOR = "GITHUB_ACTOR";
    API_URL = "GITHUB_API_URL";
    BASE_REF = "GITHUB_BASE_REF";
    ENV = "GITHUB_ENV";
    EVENT_NAME = "GITHUB_EVENT_NAME";
    EVENT_PATH = "GITHUB_EVENT_PATH";
    HEAD_REF = "GITHUB_HEAD_REF";
    JOB = "GITHUB_JOB";
    LOG = "TURBOSHARD_LOG";
    NODE = "TURBOSHARD_NODE";
    NO_COLOR = "NO_COLOR";
    OUTPUT = "GITHUB_OUTPUT";
    PATH = "GITHUB_PATH";
    REF = "GITHUB_REF";
    REF_NAME = "GITHUB_REF_NAME";
    REPOSITORY = "GITHUB_REPOSITORY";
    REPOSITORY_OWNER = "GITHUB_REPOSITORY_OWNER";
    RUNNER_ARCH = "RUNNER_ARCH";
    RUNNER_DEBUG = "RUNNER_DEBUG";
    RUNNER_NAME = "RUNNER_NAME";
    RUNNER_OS = "RUNNER_OS";
    RUNNER_TEMP = "RUNNER_TEMP";
    RUNNER_TOOL_CACHE = "RUNNER_TOOL_CACHE";
    RUN_ATTEMPT = "GITHUB_RUN_ATTEMPT";
    RUN_ID = "GITHUB_RUN_ID";
    RUN_NUMBER = "GITHUB_RUN_NUMBER";
    SERVER_URL = "GITHUB_SERVER_URL";
    SHA = "GITHUB_SHA";
    STATE = "GITHUB_STATE";
    STEP_SUMMARY = "GITHUB_STEP_SUMMARY";
    TRIGGERING_ACTOR = "GITHUB_TRIGGERING_ACTOR";
    WORKFLOW = "GITHUB_WORKFLOW";
    WORKFLOW_REF = "GITHUB_WORKFLOW_REF";
    WORKSPACE = "GITHUB_WORKSPACE";
}

impl KnownVar {
    /// What the runner sets on every step; a GitHub run without them is broken.
    pub(super) const REQUIRED_ON_GITHUB: [Self; 21] = [
        Self::REPOSITORY,
        Self::API_URL,
        Self::SERVER_URL,
        Self::RUN_ID,
        Self::RUN_ATTEMPT,
        Self::WORKFLOW_REF,
        Self::EVENT_NAME,
        Self::EVENT_PATH,
        Self::SHA,
        Self::REF,
        Self::REF_NAME,
        Self::WORKSPACE,
        Self::OUTPUT,
        Self::STEP_SUMMARY,
        Self::ENV,
        Self::PATH,
        Self::STATE,
        Self::RUNNER_OS,
        Self::RUNNER_ARCH,
        Self::RUNNER_TEMP,
        Self::RUNNER_TOOL_CACHE,
    ];
}

impl AsRef<str> for KnownVar {
    fn as_ref(&self) -> &str {
        self.0
    }
}

impl KnownVar {
    /// Refuses to start unless `GITHUB_ACTIONS` is `true`.
    pub(super) fn require_action(
        vars: &CapturedVars,
    ) -> Result<(), EnvironmentError> {
        let set = vars
            .get_value(Self::ACTIONS)
            .is_some_and(|text| text.parse() == Ok(true));
        set.then_some(()).ok_or(EnvironmentError::NotAction)
    }

    /// An error naming each variable a GitHub runner always sets that is unset.
    pub(super) fn require_runner(
        vars: &CapturedVars,
    ) -> Result<(), EnvironmentError> {
        let unset = Self::REQUIRED_ON_GITHUB
            .iter()
            .filter(|var| vars.get_value(**var).is_none());
        let names: Vec<String> = unset.map(|var| String::from(var.0)).collect();
        if names.is_empty() {
            Ok(())
        } else {
            Err(EnvironmentError::Missing {
                names: CommaList(names),
            })
        }
    }
}
