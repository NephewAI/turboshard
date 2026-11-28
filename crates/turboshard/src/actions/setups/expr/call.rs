//! The functions an expression can call.

mod builtins;
mod format;

use github_actions_expressions::call::{Call, Function};

use super::{ExprContext, ExprError, Status, Value, eval::Evaluator, hash};
use crate::environment::Reason;
use builtins::{Affix, Builtins};

/// A function applied to its evaluated arguments.
struct Applied<'a> {
    /// Which function.
    function: Function,
    /// Its arguments.
    args: &'a [Value],
    /// What the call reads.
    context: &'a ExprContext,
}

impl Evaluator<'_> {
    /// The value of a call.
    pub(super) fn call(&self, call: &Call<'_>) -> Result<Value, ExprError> {
        let args = call
            .args
            .iter()
            .map(|arg| self.eval(arg))
            .collect::<Result<Vec<_>, _>>()?;
        Applied {
            function: call.func,
            args: &args,
            context: self.context,
        }
        .value()
    }
}

impl Applied<'_> {
    /// The error for a call that can't work.
    fn fail(&self, reason: &str) -> ExprError {
        ExprError::Function {
            function: Reason::from(format!("{:?}", self.function)),
            reason: Reason::from(reason),
        }
    }

    /// Applies the function.
    fn value(&self) -> Result<Value, ExprError> {
        match self.function {
            Function::Success => Ok(self.status(Status::Success)),
            Function::Failure => Ok(self.status(Status::Failure)),
            Function::Cancelled => Ok(self.status(Status::Cancelled)),
            Function::Always => Ok(Value::Bool(true)),
            _ => self.over_values(),
        }
    }

    /// The functions over lists and text; a missing argument reads as null.
    fn over_values(&self) -> Result<Value, ExprError> {
        let (first, second) = (self.arg(0), self.arg(1));
        match self.function {
            Function::Contains => {
                Ok(Value::Bool(Builtins::contains(first, second)))
            }
            Function::StartsWith => {
                Ok(Value::Bool(Builtins::affixed(first, second, Affix::Start)))
            }
            Function::EndsWith => {
                Ok(Value::Bool(Builtins::affixed(first, second, Affix::End)))
            }
            Function::Join => {
                let separator =
                    self.args.get(1).map_or(",".to_owned(), Value::render);
                Ok(Builtins::join(first, &separator))
            }
            Function::Case => Ok(Builtins::case(self.args)),
            _ => self.data(),
        }
    }

    /// The functions that make or read text and files.
    fn data(&self) -> Result<Value, ExprError> {
        let first = self.arg(0);
        match self.function {
            Function::Format => {
                let rest = self.args.get(1..).unwrap_or_default();
                format::Format::apply(&first.render(), rest)
                    .map_err(|r| self.fail(&r))
            }
            Function::ToJSON => Ok(Value::Text(first.pretty())),
            Function::FromJSON => serde_json::from_str(&first.render())
                .map(|json| Value::from_json(&json))
                .map_err(|error| self.fail(&error.to_string())),
            _ => {
                let patterns: Vec<String> =
                    self.args.iter().map(Value::render).collect();
                hash::Hashed::files(&self.context.workspace, &patterns)
                    .map(Value::Text)
                    .map_err(|r| self.fail(&r))
            }
        }
    }

    /// Argument `at`, or null when the call has fewer.
    fn arg(&self, at: usize) -> &Value {
        self.args.get(at).unwrap_or(&Value::Null)
    }

    /// Whether the status function holds.
    fn status(&self, wanted: Status) -> Value {
        Value::Bool(self.context.status == wanted)
    }
}
