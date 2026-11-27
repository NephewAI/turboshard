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

    /// The functions that test and join lists and text.
    fn over_values(&self) -> Result<Value, ExprError> {
        match (self.function, self.args) {
            (Function::Contains, [search, item]) => {
                Ok(Value::Bool(Builtins::contains(search, item)))
            }
            (Function::StartsWith, [text, affix]) => {
                Ok(Value::Bool(Builtins::affixed(text, affix, Affix::Start)))
            }
            (Function::EndsWith, [text, affix]) => {
                Ok(Value::Bool(Builtins::affixed(text, affix, Affix::End)))
            }
            (Function::Join, [items]) => Ok(Builtins::join(items, ",")),
            (Function::Join, [items, separator]) => {
                Ok(Builtins::join(items, &separator.render()))
            }
            (Function::Case, branches) => Ok(Builtins::case(branches)),
            _ => self.data(),
        }
    }

    /// The functions that make or read text and files.
    fn data(&self) -> Result<Value, ExprError> {
        match (self.function, self.args) {
            (Function::Format, [pattern, rest @ ..]) => {
                format::Format::apply(&pattern.render(), rest)
                    .map_err(|r| self.fail(&r))
            }
            (Function::ToJSON, [value]) => Ok(Value::Text(value.pretty())),
            (Function::FromJSON, [text]) => {
                serde_json::from_str(&text.render())
                    .map(|json| Value::from_json(&json))
                    .map_err(|error| self.fail(&error.to_string()))
            }
            (Function::HashFiles, patterns) => {
                let patterns: Vec<String> =
                    patterns.iter().map(Value::render).collect();
                hash::Hashed::files(&self.context.workspace, &patterns)
                    .map(Value::Text)
                    .map_err(|r| self.fail(&r))
            }
            _ => Err(self.fail("wrong number of arguments")),
        }
    }

    /// Whether the status function holds.
    fn status(&self, wanted: Status) -> Value {
        Value::Bool(self.context.status == wanted)
    }
}
