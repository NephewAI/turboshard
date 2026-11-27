//! The functions an expression can call.

use github_actions_expressions::call::{Call, Function};

use super::{ExprContext, ExprError, Status, Value, eval::Evaluator, hash};
use crate::environment::Reason;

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
        match (self.function, self.args) {
            (Function::Success, _) => Ok(self.status(Status::Success)),
            (Function::Failure, _) => Ok(self.status(Status::Failure)),
            (Function::Cancelled, _) => Ok(self.status(Status::Cancelled)),
            (Function::Always, _) => Ok(Value::Bool(true)),
            (Function::Contains, [search, item]) => {
                Ok(Value::Bool(Self::contains(search, item)))
            }
            (Function::StartsWith, [text, affix]) => {
                Ok(Value::Bool(Self::affixed(text, affix, Affix::Start)))
            }
            (Function::EndsWith, [text, affix]) => {
                Ok(Value::Bool(Self::affixed(text, affix, Affix::End)))
            }
            (Function::Join, [items]) => Ok(Self::join(items, ",")),
            (Function::Join, [items, separator]) => {
                Ok(Self::join(items, &separator.render()))
            }
            (Function::Case, branches) => Ok(Self::case(branches)),
            _ => self.data(),
        }
    }

    /// The functions that make or read text and files.
    fn data(&self) -> Result<Value, ExprError> {
        match (self.function, self.args) {
            (Function::Format, [pattern, rest @ ..]) => {
                Self::format(&pattern.render(), rest).map_err(|r| self.fail(&r))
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

    /// `contains`: an item of a list, or a substring ignoring case.
    fn contains(search: &Value, item: &Value) -> bool {
        match search {
            Value::Array(items) => {
                items.iter().any(|each| each.loosely_equals(item))
            }
            Value::Object(_) => false,
            _ => search
                .render()
                .to_lowercase()
                .contains(&item.render().to_lowercase()),
        }
    }

    /// `startsWith` and `endsWith`: text only, ignoring case.
    fn affixed(text: &Value, affix: &Value, end: Affix) -> bool {
        let scalar =
            |v: &Value| !matches!(v, Value::Array(_) | Value::Object(_));
        if !scalar(text) || !scalar(affix) {
            return false;
        }
        let (text, affix) =
            (text.render().to_lowercase(), affix.render().to_lowercase());
        match end {
            Affix::Start => text.starts_with(&affix),
            Affix::End => text.ends_with(&affix),
        }
    }

    /// `join`: a list's items between separators; anything else as text.
    fn join(items: &Value, separator: &str) -> Value {
        match items {
            Value::Array(list) => Value::Text(
                list.iter()
                    .map(Value::render)
                    .collect::<Vec<_>>()
                    .join(separator),
            ),
            Value::Object(_) => Value::Text(String::new()),
            other => Value::Text(other.render()),
        }
    }

    /// `case(cond1, value1, ..., default)`: the first branch whose condition holds.
    fn case(branches: &[Value]) -> Value {
        let (pairs, rest) = branches.as_chunks::<2>();
        let held = pairs.iter().find(|[condition, _]| condition.truthy());
        match held {
            Some([_, value]) => value.clone(),
            None => rest.first().cloned().unwrap_or_default(),
        }
    }

    /// `format`: `{n}` takes argument n, `{{` and `}}` are braces.
    fn format(pattern: &str, args: &[Value]) -> Result<Value, String> {
        let mut out = String::new();
        let mut chars = pattern.chars().peekable();
        while let Some(ch) = chars.next() {
            match (ch, chars.peek().copied()) {
                ('{', Some('{')) | ('}', Some('}')) => {
                    out.push(ch);
                    chars.next();
                }
                ('{', _) => {
                    let digits: String = chars
                        .by_ref()
                        .take_while(|next| *next != '}')
                        .collect();
                    out.push_str(&Self::argument(&digits, args)?);
                }
                ('}', _) => return Err("a `}` with no `{`".to_owned()),
                _ => out.push(ch),
            }
        }
        Ok(Value::Text(out))
    }

    /// The argument a `{n}` names, as text.
    fn argument(digits: &str, args: &[Value]) -> Result<String, String> {
        let index: usize = digits
            .parse()
            .map_err(|_| format!("`{{{digits}}}` isn't an argument number"))?;
        args.get(index)
            .map(Value::render)
            .ok_or_else(|| format!("`{{{index}}}` has no argument"))
    }
}

/// Which end of the text `startsWith` or `endsWith` looks at.
#[derive(Debug, Clone, Copy)]
enum Affix {
    /// `startsWith`.
    Start,
    /// `endsWith`.
    End,
}
