//! What expressions read: the contexts and the job's status.

use std::path::PathBuf;

use github_actions_expressions::Expr;

use super::eval::Evaluator;
use super::{ContextName, ExprError, ExprText, Piece, Status, Value};
use crate::environment::Reason;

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
    pub(super) fn root(&self, name: ContextName) -> Result<Value, ExprError> {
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
        Evaluator { context: self }.eval(&parsed)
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
