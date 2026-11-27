//! GitHub's expression language: `${{ }}` scanning and evaluation over contexts.

mod call;
mod eval;
mod hash;
mod value;

use std::fmt;
use std::path::PathBuf;
use std::str::FromStr;

use github_actions_expressions::Expr;

use crate::environment::Reason;

pub(crate) use value::Value;

text_type!(
    /// Text that may hold `${{ }}` expressions, or a bare expression.
    ExprText
);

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
    Matrix,
    /// The steps that ran, by id.
    Steps,
    /// The job's status.
    Job,
    /// A composite action's inputs.
    Inputs,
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

/// How the shard or the steps so far are doing, for `success()` and friends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Status {
    /// Nothing has failed.
    Success,
    /// Something failed.
    Failure,
    /// The run was cancelled.
    Cancelled,
}

/// Something wrong in an expression.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ExprError {
    /// The expression doesn't parse.
    #[error("`{text}` isn't a valid expression: {reason}")]
    Parse {
        /// The expression.
        text: ExprText,
        /// What the parser said.
        reason: Reason,
    },
    /// A `${{` with no closing `}}`.
    #[error("`${{{{` in `{text}` is never closed with `}}}}`")]
    Unclosed {
        /// The text it opened in.
        text: ExprText,
    },
    /// A context the run doesn't supply.
    #[error("the `{name}` context isn't available to a setup")]
    Unavailable {
        /// The context as written.
        name: Reason,
    },
    /// A function was given something it can't use.
    #[error("{function}: {reason}")]
    Function {
        /// The function.
        function: Reason,
        /// What was wrong.
        reason: Reason,
    },
}

impl FromStr for ContextName {
    type Err = std::convert::Infallible;

    /// Reads a context's name without regard to case.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard::actions::setups::ContextName;
    ///
    /// assert_eq!("GitHub".parse(), Ok(ContextName::Github));
    /// assert_eq!("secrets".parse(), Ok(ContextName::Secrets));
    /// ```
    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Ok(match name.to_ascii_lowercase().as_str() {
            "github" => Self::Github,
            "runner" => Self::Runner,
            "env" => Self::Env,
            "matrix" => Self::Matrix,
            "steps" => Self::Steps,
            "job" => Self::Job,
            "inputs" => Self::Inputs,
            "secrets" => Self::Secrets,
            "vars" => Self::Vars,
            "needs" => Self::Needs,
            "strategy" => Self::Strategy,
            _ => Self::Other,
        })
    }
}

impl fmt::Display for ContextName {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::Github => "github",
            Self::Runner => "runner",
            Self::Env => "env",
            Self::Matrix => "matrix",
            Self::Steps => "steps",
            Self::Job => "job",
            Self::Inputs => "inputs",
            Self::Secrets => "secrets",
            Self::Vars => "vars",
            Self::Needs => "needs",
            Self::Strategy => "strategy",
            Self::Other => "unknown",
        })
    }
}

impl fmt::Display for Status {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::Success => "success",
            Self::Failure => "failure",
            Self::Cancelled => "cancelled",
        })
    }
}

/// A piece of text: plain, or an expression's body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Piece<'a> {
    /// Text outside any `${{ }}`.
    Plain(&'a str),
    /// What lies between `${{` and `}}`.
    Expression(&'a str),
}

impl Piece<'_> {
    /// The pieces of `text` in order.
    pub(crate) fn split(text: &str) -> Result<Vec<Piece<'_>>, ExprError> {
        let mut pieces = Vec::new();
        let mut rest = text;
        while let Some((before, after)) = rest.split_once("${{") {
            if !before.is_empty() {
                pieces.push(Piece::Plain(before));
            }
            let end =
                Self::close(after).ok_or_else(|| ExprError::Unclosed {
                    text: ExprText::from(text),
                })?;
            let (body, tail) = after.split_at(end);
            pieces.push(Piece::Expression(body));
            rest = tail.strip_prefix("}}").unwrap_or(tail);
        }
        if !rest.is_empty() {
            pieces.push(Piece::Plain(rest));
        }
        Ok(pieces)
    }

    /// Where the `}}` closing an expression starts, past any quoted `}}`.
    fn close(text: &str) -> Option<usize> {
        let mut quoted = false;
        let mut chars = text.char_indices().peekable();
        while let Some((at, ch)) = chars.next() {
            if ch == '\'' {
                quoted = !quoted;
            } else if !quoted
                && ch == '}'
                && chars.peek().is_some_and(|n| n.1 == '}')
            {
                return Some(at);
            }
        }
        None
    }
}

/// What expressions read: the contexts, as values, and the job's status.
#[derive(Debug, Clone)]
pub(crate) struct ExprContext {
    /// The `github` context.
    pub(crate) github: Value,
    /// The `runner` context.
    pub(crate) runner: Value,
    /// The `env` context.
    pub(crate) env: Value,
    /// The `matrix` context.
    pub(crate) matrix: Value,
    /// The `steps` context.
    pub(crate) steps: Value,
    /// The `inputs` context, inside a composite action.
    pub(crate) inputs: Option<Value>,
    /// What `success()` and `failure()` judge.
    pub(crate) status: Status,
    /// Where `hashFiles` looks.
    pub(crate) workspace: PathBuf,
}

impl ExprContext {
    /// The value of a context by name.
    fn root(&self, name: ContextName) -> Result<Value, ExprError> {
        match name {
            ContextName::Github => Ok(self.github.clone()),
            ContextName::Runner => Ok(self.runner.clone()),
            ContextName::Env => Ok(self.env.clone()),
            ContextName::Matrix => Ok(self.matrix.clone()),
            ContextName::Steps => Ok(self.steps.clone()),
            ContextName::Job => {
                Ok(Value::object([("status", Value::text(&self.status))]))
            }
            ContextName::Inputs => Ok(self.inputs.clone().unwrap_or_default()),
            other => Err(ExprError::Unavailable {
                name: Reason::from(other.to_string()),
            }),
        }
    }

    /// Evaluates one expression, without its `${{ }}`.
    pub(crate) fn evaluate(&self, body: &str) -> Result<Value, ExprError> {
        let parsed = Expr::parse(body).map_err(|error| ExprError::Parse {
            text: ExprText::from(body),
            reason: Reason::from(error.to_string()),
        })?;
        eval::Evaluator { context: self }.eval(&parsed)
    }

    /// Text with every `${{ }}` replaced by its value.
    pub(crate) fn interpolate(&self, text: &str) -> Result<String, ExprError> {
        let mut out = String::new();
        for piece in Piece::split(text)? {
            match piece {
                Piece::Plain(plain) => out.push_str(plain),
                Piece::Expression(body) => {
                    out.push_str(&self.evaluate(body)?.render());
                }
            }
        }
        Ok(out)
    }

    /// A step's `if`: bare or wrapped in `${{ }}`, true when its value is.
    pub(crate) fn condition(&self, text: &str) -> Result<bool, ExprError> {
        let trimmed = text.trim();
        if trimmed.contains("${{") {
            let wrapped = trimmed
                .strip_prefix("${{")
                .and_then(|t| t.strip_suffix("}}"));
            return match wrapped {
                Some(body) if !body.contains("${{") => {
                    Ok(self.evaluate(body)?.truthy())
                }
                _ => Ok(Value::Text(self.interpolate(trimmed)?).truthy()),
            };
        }
        Ok(self.evaluate(trimmed)?.truthy())
    }
}

#[cfg(test)]
mod tests;
