//! The contexts an expression can name.

use std::fmt;
use std::str::FromStr;

/// A context an expression can read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ContextName {
    /// The run, from the `GITHUB_*` variables and the event.
    Github,
    /// The runner.
    Runner,
    /// The environment variables.
    Env,
    /// The shard's matrix entry.
    MatrixContext,
    /// The steps that ran, by id.
    Steps,
    /// The job's status.
    Job,
    /// A composite action's inputs.
    ActionInputs,
    /// Secrets, which `run` never supplies.
    Secrets,
    /// Variables, which `run` never supplies.
    Vars,
    /// Other jobs' outputs, which `run` never supplies.
    Needs,
    /// A matrix strategy's own values, which a shard job doesn't have.
    Strategy,
    /// A context `run` doesn't know.
    Other,
}

impl ContextName {
    /// Every named context with the word that spells it.
    const SPELLINGS: [(Self, &'static str); 11] = [
        (Self::Github, "github"),
        (Self::Runner, "runner"),
        (Self::Env, "env"),
        (Self::MatrixContext, "matrix"),
        (Self::Steps, "steps"),
        (Self::Job, "job"),
        (Self::ActionInputs, "inputs"),
        (Self::Secrets, "secrets"),
        (Self::Vars, "vars"),
        (Self::Needs, "needs"),
        (Self::Strategy, "strategy"),
    ];
}

impl FromStr for ContextName {
    type Err = std::convert::Infallible;

    /// Reads a context's name without regard to case.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_setups::ContextName;
    ///
    /// assert_eq!("GitHub".parse(), Ok(ContextName::Github));
    /// assert_eq!("secrets".parse(), Ok(ContextName::Secrets));
    /// ```
    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Ok(Self::SPELLINGS
            .iter()
            .find(|(_, word)| word.eq_ignore_ascii_case(name))
            .map_or(Self::Other, |(context, _)| *context))
    }
}

impl fmt::Display for ContextName {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let word = Self::SPELLINGS
            .iter()
            .find(|(context, _)| context == self)
            .map_or("unknown", |(_, word)| word);
        out.write_str(word)
    }
}
