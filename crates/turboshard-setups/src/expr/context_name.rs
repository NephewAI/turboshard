//! This module holds the names of the contexts that an expression can read.

use std::fmt;
use std::str::FromStr;

/// # Expression Context Name
///
/// A context that an expression can read, such as `github` or `steps`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ContextName {
    /// The `github` context, from the `GITHUB_*` variables and the event.
    Github,
    /// The `runner` context.
    Runner,
    /// The `env` context, which holds the environment variables.
    Env,
    /// The `matrix` context, which holds the matrix entry of the shard.
    Matrix,
    /// The `steps` context, which holds the steps that ran by id.
    Steps,
    /// The `job` context, which holds the status of the job.
    Job,
    /// The `inputs` context, which holds the inputs of a composite action.
    Inputs,
    /// The `secrets` context, which `run` never supplies.
    Secrets,
    /// The `vars` context, which holds the repository's variables.
    Vars,
    /// The `needs` context, which holds the outputs of the jobs that this
    /// job needs.
    Needs,
    /// The `strategy` context, which a shard job does not have.
    Strategy,
    /// A context that `run` does not know.
    Unknown,
}

impl ContextName {
    /// Lists every named context with the word that spells it.
    const SPELLINGS: [(Self, &'static str); 11] = [
        (Self::Github, "github"),
        (Self::Runner, "runner"),
        (Self::Env, "env"),
        (Self::Matrix, "matrix"),
        (Self::Steps, "steps"),
        (Self::Job, "job"),
        (Self::Inputs, "inputs"),
        (Self::Secrets, "secrets"),
        (Self::Vars, "vars"),
        (Self::Needs, "needs"),
        (Self::Strategy, "strategy"),
    ];
}

impl FromStr for ContextName {
    type Err = std::convert::Infallible;

    /// # Context Name Parser
    ///
    /// Reads the name of a context without regard to case. An unrecognized name
    /// is `Unknown`.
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
            .map_or(Self::Unknown, |(context, _)| *context))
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
