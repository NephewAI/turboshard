//! The name of a probed fleet and where its token came from, for the plan log.

use std::fmt;

use turboshard_plan::PoolName;

/// # Token Source
///
/// Where the token of a fleet's probe came from, as the plan log says it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum TokenSource {
    /// The run's own token, because the pool names no other.
    Run,
    /// The secret that the pool's `token-env` names.
    Env(String),
    /// The run's token, because the pool's `token-env` variable is unset.
    EnvUnset(String),
    /// The output of a plan hook, named as `hook.output`.
    Hook(String),
    /// The run's token, because the pool's plan hook gave no token.
    HookGaveNone(String),
}

impl TokenSource {
    /// Names the source of a token that a `token-env` variable may have given.
    pub(super) fn from_env(name: String, found: bool) -> Self {
        if found {
            Self::Env(name)
        } else {
            Self::EnvUnset(name)
        }
    }

    /// Names the source of a token that a plan hook output may have given.
    pub(super) fn from_hook(output: String, found: bool) -> Self {
        if found {
            Self::Hook(output)
        } else {
            Self::HookGaveNone(output)
        }
    }
}

impl fmt::Display for TokenSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Run => write!(f, "token from the run"),
            Self::Env(name) => write!(f, "token from env {name}"),
            Self::EnvUnset(name) => {
                write!(f, "token from the run, as env {name} is unset")
            }
            Self::Hook(output) => write!(f, "token from hook {output}"),
            Self::HookGaveNone(output) => {
                write!(f, "token from the run, as hook {output} gave none")
            }
        }
    }
}

/// # Fleet Id
///
/// A probed fleet: its pool and the source of its token. It prints as the
/// pool's name.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct FleetId {
    /// The fixed-fleet pool.
    pub(super) pool: PoolName,
    /// Where the probe's token came from.
    pub(super) token: TokenSource,
}

impl fmt::Display for FleetId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.pool)
    }
}
