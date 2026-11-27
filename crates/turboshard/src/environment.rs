//! The one place that reads the process environment.

mod action;
mod inputs;

use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;
use std::str::FromStr;

use bolero_generator::TypeGenerator;

use crate::exit::{Classified, Exit};

pub use action::Action;
pub use inputs::{
    FieldError, InputError, InputName, InputValue, Inputs, JsonInput,
};

text_type!(
    /// The name of an environment variable.
    VarName
);

text_type!(
    /// The value of an environment variable.
    VarValue
);

text_type!(
    /// Why a variable's value was refused.
    Reason
);

text_type!(
    /// The repository as `owner/name`.
    Repository
);

text_type!(
    /// The GitHub API's base URL.
    ApiUrl
);

text_type!(
    /// The GitHub server's base URL.
    ServerUrl
);

text_type!(
    /// The workflow ref, such as `owner/repo/.github/workflows/ci.yml@refs/heads/main`.
    WorkflowRef
);

text_type!(
    /// The event that triggered the run, such as `pull_request`.
    EventName
);

text_type!(
    /// The commit the run is for.
    Sha
);

text_type!(
    /// The full ref that triggered the run, such as `refs/pull/7/merge`.
    GitRef
);

text_type!(
    /// The short ref name, such as `main` or `7/merge`.
    RefName
);

text_type!(
    /// The source branch of a pull request; empty on other events.
    HeadRef
);

text_type!(
    /// The runner's name.
    RunnerName
);

text_type!(
    /// What the shim set `TURBOSHARD_NO_MATCHING_BUILD` to: the pinned turbo, or `range`.
    NoMatchingBuild
);

/// The workflow run's id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TypeGenerator)]
pub struct RunId(pub u64);

/// How many times the run has been attempted, from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TypeGenerator)]
pub struct RunAttempt(pub u32);

/// A token or other value that must not print.
#[derive(Clone, PartialEq, Eq, TypeGenerator)]
pub struct Secret(String);

/// Where turboshard runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum Host {
    /// A GitHub Actions runner, where `GITHUB_ACTIONS` is `true`.
    Github,
    /// Anywhere else, such as a developer's machine.
    Local,
}

/// Whether `NO_COLOR` asks for plain text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum NoColor {
    /// `NO_COLOR` is set and not empty.
    Requested,
    /// Anything else.
    Unset,
}

/// A fault the test suite injects through `TURBOSHARD_TEST_FAULT`, never an action input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum Fault {
    /// No fault, as in every real run.
    None,
    /// A panic after logging is up.
    Panic,
}

/// How chatty turboshard is on stderr.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TypeGenerator)]
pub enum LogLevel {
    /// Errors only.
    Error,
    /// Warnings and errors, the default.
    Warn,
    /// Progress lines too.
    Info,
    /// Diagnosis, the level under `RUNNER_DEBUG`.
    Debug,
    /// Everything.
    Trace,
}

/// Whether the job was re-run with debug logging.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum RunnerDebug {
    /// `RUNNER_DEBUG` is `1`.
    On,
    /// Anything else.
    Off,
}

/// The runner's operating system, from `RUNNER_OS`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum RunnerOs {
    /// `Linux`.
    Linux,
    /// `Windows`.
    Windows,
    /// `macOS`.
    MacOs,
}

/// The runner's architecture, from `RUNNER_ARCH`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum RunnerArch {
    /// `X86`.
    X86,
    /// `X64`.
    X64,
    /// `ARM`.
    Arm,
    /// `ARM64`.
    Arm64,
}

/// What a value should have been, from a parse that refused it.
#[derive(Debug, thiserror::Error)]
#[error("expected {0}")]
pub struct Expected(&'static str);

/// The variables that are missing from a GitHub runner, in the order checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VarNames(pub Vec<VarName>);

/// A variable that is missing or that doesn't parse.
#[derive(Debug, thiserror::Error)]
pub enum EnvironmentError {
    /// The runner always sets these, so this isn't a GitHub Actions step.
    #[error(
        "{names} must be set on a GitHub runner; run turboshard as a step of an action, or unset GITHUB_ACTIONS"
    )]
    Missing {
        /// Each variable that is unset.
        names: VarNames,
    },
    /// ghactions couldn't read the action's inputs.
    #[error("couldn't read the action's inputs")]
    Action(#[from] ghactions::ActionsError),
    /// A value that should be a number, a level or a name from a list.
    #[error("{name} is `{value}`, which doesn't parse: {reason}")]
    Invalid {
        /// The variable.
        name: VarName,
        /// What it holds.
        value: VarValue,
        /// Why it was refused.
        reason: Reason,
    },
}

/// Where the runner collects a step's file commands.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RunnerFiles {
    /// `GITHUB_OUTPUT`, the step's outputs.
    pub output: Option<PathBuf>,
    /// `GITHUB_STEP_SUMMARY`, the step's Markdown summary.
    pub summary: Option<PathBuf>,
    /// `GITHUB_ENV`, variables for later steps.
    pub env: Option<PathBuf>,
    /// `GITHUB_PATH`, directories for later steps' `PATH`.
    pub path: Option<PathBuf>,
    /// `GITHUB_STATE`, state for the action's post step.
    pub state: Option<PathBuf>,
}

/// The workflow run, from the `GITHUB_*` variables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunContext {
    /// Whether this is a GitHub runner.
    pub host: Host,
    /// `GITHUB_REPOSITORY`.
    pub repository: Option<Repository>,
    /// `GITHUB_API_URL`.
    pub api_url: Option<ApiUrl>,
    /// `GITHUB_SERVER_URL`.
    pub server_url: Option<ServerUrl>,
    /// `GITHUB_RUN_ID`.
    pub run_id: Option<RunId>,
    /// `GITHUB_RUN_ATTEMPT`.
    pub run_attempt: Option<RunAttempt>,
    /// `GITHUB_WORKFLOW_REF`.
    pub workflow_ref: Option<WorkflowRef>,
    /// `GITHUB_EVENT_NAME`.
    pub event_name: Option<EventName>,
    /// `GITHUB_EVENT_PATH`, the file holding the event's payload.
    pub event_path: Option<PathBuf>,
    /// `GITHUB_SHA`.
    pub sha: Option<Sha>,
    /// `GITHUB_REF`.
    pub git_ref: Option<GitRef>,
    /// `GITHUB_REF_NAME`.
    pub ref_name: Option<RefName>,
    /// `GITHUB_HEAD_REF`, set on pull requests only.
    pub head_ref: Option<HeadRef>,
    /// `GITHUB_WORKSPACE`, where the repository is checked out.
    pub workspace: Option<PathBuf>,
}

/// The runner, from the `RUNNER_*` variables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunnerContext {
    /// `RUNNER_OS`.
    pub os: Option<RunnerOs>,
    /// `RUNNER_ARCH`.
    pub arch: Option<RunnerArch>,
    /// `RUNNER_TEMP`.
    pub temp: Option<PathBuf>,
    /// `RUNNER_TOOL_CACHE`.
    pub tool_cache: Option<PathBuf>,
    /// `RUNNER_NAME`.
    pub name: Option<RunnerName>,
    /// `RUNNER_DEBUG`.
    pub debug: RunnerDebug,
}

/// What turboshard itself reads from the environment, once, at startup.
#[derive(Debug, Clone)]
pub struct Environment {
    /// The action's inputs, from `INPUT_*`, hyphens kept.
    pub inputs: Inputs,
    /// The runner's file commands.
    pub files: RunnerFiles,
    /// The workflow run.
    pub run: RunContext,
    /// The runner.
    pub runner: RunnerContext,
    /// The log level: `TURBOSHARD_LOG`, else debug under `RUNNER_DEBUG`, else warn.
    pub log: LogLevel,
    /// `TURBOSHARD_NO_MATCHING_BUILD`, set when the shim found no build for the repository's turbo.
    pub no_matching_build: Option<NoMatchingBuild>,
    /// Whether `NO_COLOR` is set.
    pub no_color: NoColor,
    /// The fault the tests inject, if any.
    pub fault: Fault,
    /// The running binary, which install puts on `PATH`.
    pub executable: Option<PathBuf>,
    /// Every variable, kept private so only named secrets leave.
    vars: Vars,
}

/// An environment variable's name.
#[derive(Debug, Clone, Copy)]
struct Var(&'static str);

/// The whole environment, which never prints.
#[derive(Clone, Default)]
struct Vars(BTreeMap<VarName, VarValue>);

/// Declares the variables turboshard reads, each documented with its name.
macro_rules! vars {
    ($($constant:ident = $name:literal;)*) => {
        impl Var {
            $(
                #[doc = concat!("`", $name, "`.")]
                const $constant: Self = Self($name);
            )*
        }
    };
}

vars! {
    ACTIONS = "GITHUB_ACTIONS";
    API_URL = "GITHUB_API_URL";
    ENV = "GITHUB_ENV";
    EVENT_NAME = "GITHUB_EVENT_NAME";
    EVENT_PATH = "GITHUB_EVENT_PATH";
    HEAD_REF = "GITHUB_HEAD_REF";
    LOG = "TURBOSHARD_LOG";
    NO_COLOR = "NO_COLOR";
    TEST_FAULT = "TURBOSHARD_TEST_FAULT";
    NO_MATCHING_BUILD = "TURBOSHARD_NO_MATCHING_BUILD";
    OUTPUT = "GITHUB_OUTPUT";
    PATH = "GITHUB_PATH";
    REF = "GITHUB_REF";
    REF_NAME = "GITHUB_REF_NAME";
    REPOSITORY = "GITHUB_REPOSITORY";
    RUNNER_ARCH = "RUNNER_ARCH";
    RUNNER_DEBUG = "RUNNER_DEBUG";
    RUNNER_NAME = "RUNNER_NAME";
    RUNNER_OS = "RUNNER_OS";
    RUNNER_TEMP = "RUNNER_TEMP";
    RUNNER_TOOL_CACHE = "RUNNER_TOOL_CACHE";
    RUN_ATTEMPT = "GITHUB_RUN_ATTEMPT";
    RUN_ID = "GITHUB_RUN_ID";
    SERVER_URL = "GITHUB_SERVER_URL";
    SHA = "GITHUB_SHA";
    STATE = "GITHUB_STATE";
    STEP_SUMMARY = "GITHUB_STEP_SUMMARY";
    WORKFLOW_REF = "GITHUB_WORKFLOW_REF";
    WORKSPACE = "GITHUB_WORKSPACE";
}

impl Var {
    /// What the runner sets on every step, so a GitHub run without them is broken.
    const REQUIRED_ON_GITHUB: [Self; 21] = [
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

impl Vars {
    /// The value of a variable.
    fn get(&self, var: Var) -> Option<&VarValue> {
        self.0.get(var.0)
    }

    /// A variable's text as a string-like type.
    fn text<T: From<String>>(&self, var: Var) -> Option<T> {
        self.get(var).map(|value| T::from(value.to_string()))
    }

    /// A variable as a path.
    fn path(&self, var: Var) -> Option<PathBuf> {
        self.get(var).map(|value| PathBuf::from(value.as_ref()))
    }

    /// A variable parsed into a number or an enum.
    fn parsed<T>(&self, var: Var) -> Result<Option<T>, EnvironmentError>
    where
        T: FromStr,
        T::Err: fmt::Display,
    {
        let parse = |value: &VarValue| {
            value.as_ref().parse::<T>().map_err(|error| {
                EnvironmentError::Invalid {
                    name: VarName::from(var.0),
                    value: value.clone(),
                    reason: Reason::from(error.to_string()),
                }
            })
        };
        self.get(var).map(parse).transpose()
    }

    /// Where this is running, from `GITHUB_ACTIONS`.
    fn host(&self) -> Host {
        Host::of(self.get(Var::ACTIONS).map(AsRef::as_ref))
    }

    /// Whether `NO_COLOR` asks for plain text: set, and not empty.
    fn no_color(&self) -> NoColor {
        let set = self
            .get(Var::NO_COLOR)
            .is_some_and(|v| !v.as_ref().is_empty());
        if set {
            NoColor::Requested
        } else {
            NoColor::Unset
        }
    }

    /// The injected fault, if `TURBOSHARD_TEST_FAULT` names one.
    fn fault(&self) -> Result<Fault, EnvironmentError> {
        Ok(self.parsed(Var::TEST_FAULT)?.unwrap_or(Fault::None))
    }

    /// An error naming every variable a GitHub runner always sets that is unset.
    fn require_on_github(&self, host: Host) -> Result<(), EnvironmentError> {
        let unset = Var::REQUIRED_ON_GITHUB
            .iter()
            .filter(|var| self.get(**var).is_none());
        let names: Vec<VarName> =
            unset.map(|var| VarName::from(var.0)).collect();
        match host {
            Host::Github if !names.is_empty() => {
                Err(EnvironmentError::Missing {
                    names: VarNames(names),
                })
            }
            Host::Github | Host::Local => Ok(()),
        }
    }

    /// `TURBOSHARD_LOG`, else debug under `RUNNER_DEBUG`, else warn.
    fn log_level(
        &self,
        debug: RunnerDebug,
    ) -> Result<LogLevel, EnvironmentError> {
        let fallback = match debug {
            RunnerDebug::On => LogLevel::Debug,
            RunnerDebug::Off => LogLevel::Warn,
        };
        Ok(self.parsed(Var::LOG)?.unwrap_or(fallback))
    }

    /// The `INPUT_*` variables, with the prefix cut and names lower-cased.
    fn inputs(&self) -> Inputs {
        let named = self.0.iter().filter_map(|(name, value)| {
            let input = name.as_ref().strip_prefix("INPUT_")?;
            Some((
                InputName::from(input.to_ascii_lowercase()),
                InputValue::from(value.to_string()),
            ))
        });
        named.collect()
    }
}

impl fmt::Debug for Vars {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Vars")
            .field("count", &self.0.len())
            .finish_non_exhaustive()
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(..)")
    }
}

impl AsRef<str> for Secret {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl From<String> for Secret {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl fmt::Display for VarNames {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names: Vec<&str> = self.0.iter().map(AsRef::as_ref).collect();
        f.write_str(&names.join(", "))
    }
}

impl Host {
    /// The host `GITHUB_ACTIONS` names: `true` is GitHub.
    fn of(value: Option<&str>) -> Self {
        if value.is_some_and(|text| text.parse() == Ok(true)) {
            Self::Github
        } else {
            Self::Local
        }
    }

    /// The host of this process, read straight from `GITHUB_ACTIONS`, for errors before the environment is built.
    #[must_use]
    pub fn of_process() -> Self {
        let value = std::env::var(Var::ACTIONS.0).ok();
        Self::of(value.as_deref())
    }
}

impl Classified for EnvironmentError {
    fn exit(&self) -> Exit {
        Exit::Config
    }
}

impl FromStr for LogLevel {
    type Err = Expected;

    fn from_str(text: &str) -> Result<Self, Expected> {
        match text.to_ascii_lowercase().as_str() {
            "error" => Ok(Self::Error),
            "warn" => Ok(Self::Warn),
            "info" => Ok(Self::Info),
            "debug" => Ok(Self::Debug),
            "trace" => Ok(Self::Trace),
            _ => Err(Expected("error, warn, info, debug or trace")),
        }
    }
}

impl Fault {
    /// Causes the fault, if there is one: a real panic out of std, a radix past 36.
    pub fn inject(self) {
        match self {
            Self::None => {}
            Self::Panic => {
                let digit = char::from_digit(0, u32::MAX);
                tracing::debug!(?digit, "the fault that should have panicked");
            }
        }
    }
}

impl FromStr for Fault {
    type Err = Expected;

    fn from_str(text: &str) -> Result<Self, Expected> {
        match text {
            "panic" => Ok(Self::Panic),
            _ => Err(Expected("panic")),
        }
    }
}

impl FromStr for RunnerOs {
    type Err = Expected;

    fn from_str(text: &str) -> Result<Self, Expected> {
        match text {
            "Linux" => Ok(Self::Linux),
            "Windows" => Ok(Self::Windows),
            "macOS" => Ok(Self::MacOs),
            _ => Err(Expected("Linux, Windows or macOS")),
        }
    }
}

impl FromStr for RunnerArch {
    type Err = Expected;

    fn from_str(text: &str) -> Result<Self, Expected> {
        match text {
            "X86" => Ok(Self::X86),
            "X64" => Ok(Self::X64),
            "ARM" => Ok(Self::Arm),
            "ARM64" => Ok(Self::Arm64),
            _ => Err(Expected("X86, X64, ARM or ARM64")),
        }
    }
}

impl FromStr for RunId {
    type Err = std::num::ParseIntError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        text.parse().map(Self)
    }
}

impl FromStr for RunAttempt {
    type Err = std::num::ParseIntError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        text.parse().map(Self)
    }
}

impl RunnerFiles {
    /// The file commands' paths from `GITHUB_OUTPUT` and its siblings.
    fn from_vars(vars: &Vars) -> Self {
        Self {
            output: vars.path(Var::OUTPUT),
            summary: vars.path(Var::STEP_SUMMARY),
            env: vars.path(Var::ENV),
            path: vars.path(Var::PATH),
            state: vars.path(Var::STATE),
        }
    }
}

impl RunContext {
    /// The run from the `GITHUB_*` variables.
    fn from_vars(vars: &Vars) -> Result<Self, EnvironmentError> {
        Ok(Self {
            host: vars.host(),
            repository: vars.text(Var::REPOSITORY),
            api_url: vars.text(Var::API_URL),
            server_url: vars.text(Var::SERVER_URL),
            run_id: vars.parsed(Var::RUN_ID)?,
            run_attempt: vars.parsed(Var::RUN_ATTEMPT)?,
            workflow_ref: vars.text(Var::WORKFLOW_REF),
            event_name: vars.text(Var::EVENT_NAME),
            event_path: vars.path(Var::EVENT_PATH),
            sha: vars.text(Var::SHA),
            git_ref: vars.text(Var::REF),
            ref_name: vars.text(Var::REF_NAME),
            head_ref: vars.text(Var::HEAD_REF),
            workspace: vars.path(Var::WORKSPACE),
        })
    }

    /// Whether this is a GitHub runner.
    #[must_use]
    pub fn on_github(&self) -> bool {
        self.host == Host::Github
    }
}

impl RunnerContext {
    /// The runner from the `RUNNER_*` variables.
    fn from_vars(vars: &Vars) -> Result<Self, EnvironmentError> {
        let debug = vars
            .get(Var::RUNNER_DEBUG)
            .is_some_and(|v| v.as_ref().trim().parse::<u8>() == Ok(1));
        Ok(Self {
            os: vars.parsed(Var::RUNNER_OS)?,
            arch: vars.parsed(Var::RUNNER_ARCH)?,
            temp: vars.path(Var::RUNNER_TEMP),
            tool_cache: vars.path(Var::RUNNER_TOOL_CACHE),
            name: vars.text(Var::RUNNER_NAME),
            debug: if debug {
                RunnerDebug::On
            } else {
                RunnerDebug::Off
            },
        })
    }
}

impl Environment {
    /// Reads the process environment and the action's inputs, the one place that does.
    pub fn read() -> Result<Self, EnvironmentError> {
        let text = |(name, value): (std::ffi::OsString, std::ffi::OsString)| {
            Some((
                VarName::from(name.into_string().ok()?),
                VarValue::from(value.into_string().ok()?),
            ))
        };
        let vars = Vars(std::env::vars_os().filter_map(text).collect());
        let environment = Self::build(vars, Action::read()?)?;
        Ok(Self {
            executable: std::env::current_exe().ok(),
            ..environment
        })
    }

    /// The same environment with the running binary at `path`.
    #[must_use]
    pub fn with_executable(self, path: PathBuf) -> Self {
        Self {
            executable: Some(path),
            ..self
        }
    }

    /// Builds the environment from given variables, as tests do.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard::environment::{Environment, LogLevel, VarName, VarValue};
    ///
    /// let pairs = [("RUNNER_DEBUG", "1"), ("TURBO_TOKEN", "s3cret")];
    /// let environment = Environment::from_pairs(
    ///     pairs.into_iter().map(|(n, v)| (VarName::from(n), VarValue::from(v))),
    /// )
    /// .unwrap();
    /// assert_eq!(environment.log, LogLevel::Debug);
    /// assert!(environment.secret(&VarName::from("TURBO_TOKEN")).is_some());
    /// ```
    pub fn from_pairs(
        pairs: impl IntoIterator<Item = (VarName, VarValue)>,
    ) -> Result<Self, EnvironmentError> {
        let vars = Vars(pairs.into_iter().collect());
        let inputs = vars.inputs();
        Self::build(vars, inputs)
    }

    /// The environment from its variables and the inputs read for the action.
    fn build(vars: Vars, inputs: Inputs) -> Result<Self, EnvironmentError> {
        let run = RunContext::from_vars(&vars)?;
        vars.require_on_github(run.host)?;
        let runner = RunnerContext::from_vars(&vars)?;
        Ok(Self {
            inputs,
            files: RunnerFiles::from_vars(&vars),
            log: vars.log_level(runner.debug)?,
            no_matching_build: vars.text(Var::NO_MATCHING_BUILD),
            no_color: vars.no_color(),
            fault: vars.fault()?,
            executable: None,
            run,
            runner,
            vars,
        })
    }

    /// The value of the variable named, for a pool's `token-env`; the rest stays private.
    #[must_use]
    pub fn secret(&self, name: &VarName) -> Option<Secret> {
        self.vars.0.get(name).map(|value| Secret(value.to_string()))
    }

    /// The `github-token` input, which the action defaults to the job's token.
    #[must_use]
    pub fn github_token(&self) -> Option<Secret> {
        let token = self.inputs.get(&InputName::from("github-token"))?;
        Some(Secret(token.to_string()))
    }
}

#[cfg(test)]
mod tests;
