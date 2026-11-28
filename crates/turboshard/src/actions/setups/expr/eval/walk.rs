//! Walking a context's parts: `.name`, `[index]` and `.*`.

use github_actions_expressions::Expr;
use github_actions_expressions::{SpannedExpr, context::Context};

use super::{ContextName, Evaluator, ExprError, Value};

impl Evaluator<'_> {
    /// A context's value: its head, then each `.name`, `[index]` and `.*`.
    pub(super) fn walk(
        &self,
        context: &Context<'_>,
    ) -> Result<Value, ExprError> {
        let mut at = Walk {
            value: Value::Null,
            filtered: false,
        };
        for (index, part) in context.parts.iter().enumerate() {
            at = if index == 0 {
                self.head(part)?
            } else {
                self.step(at, part)?
            };
        }
        Ok(at.value)
    }

    /// Where a walk starts: a context by name, or whatever the part gives.
    fn head(&self, part: &SpannedExpr<'_>) -> Result<Walk, ExprError> {
        let value = match &part.inner {
            Expr::Identifier(name) => self
                .context
                .root(name.as_str().parse().unwrap_or(ContextName::Other))?,
            _ => self.eval(part)?,
        };
        Ok(Walk {
            value,
            filtered: false,
        })
    }

    /// Whether a part is `.*` or `[*]`.
    fn is_star(part: &SpannedExpr<'_>) -> bool {
        match &part.inner {
            Expr::Star => true,
            Expr::Index(inner) => matches!(inner.inner, Expr::Star),
            _ => false,
        }
    }

    /// One access on where the walk is.
    fn step(
        &self,
        at: Walk,
        part: &SpannedExpr<'_>,
    ) -> Result<Walk, ExprError> {
        if Self::is_star(part) {
            return Ok(at.each());
        }
        let inner = match &part.inner {
            Expr::Index(inner) => inner.as_ref(),
            _ => part,
        };
        let key = match &part.inner {
            Expr::Identifier(name) => Value::Text(name.as_str().to_owned()),
            _ => self.eval(inner)?,
        };
        Ok(at.access(&key))
    }
}

/// Where a context walk has got to.
struct Walk {
    /// The value so far.
    value: Value,
    /// Whether it is a list a `*` made, which later accesses map over.
    filtered: bool,
}

impl Walk {
    /// Spreads the value, or each item of a list a `*` made, into one list.
    fn each(self) -> Self {
        let items = if self.filtered {
            self.value.each().iter().flat_map(Value::each).collect()
        } else {
            self.value.each()
        };
        Self::filtered(Value::array(items))
    }

    /// The member or item `key`, of each item when filtered.
    fn access(self, key: &Value) -> Self {
        if !self.filtered {
            return Self {
                value: self.value.at(key),
                filtered: false,
            };
        }
        let kept = self
            .value
            .each()
            .iter()
            .map(|item| item.at(key))
            .filter(|found| *found != Value::Null)
            .collect();
        Self::filtered(Value::array(kept))
    }

    /// A list made by a `*`.
    fn filtered(value: Value) -> Self {
        Self {
            value,
            filtered: true,
        }
    }
}
