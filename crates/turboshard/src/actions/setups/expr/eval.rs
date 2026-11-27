//! Walking a parsed expression to a value.

use github_actions_expressions::{
    Expr, SpannedExpr,
    context::Context,
    literal::Literal,
    op::{BinExpr, BinOp, UnOp},
};

use super::{ContextName, ExprContext, ExprError, Value};

/// Evaluates expressions against a context.
pub(super) struct Evaluator<'c> {
    /// What the expression reads.
    pub(super) context: &'c ExprContext,
}

impl Evaluator<'_> {
    /// The value of `expr`.
    pub(super) fn eval(
        &self,
        expr: &SpannedExpr<'_>,
    ) -> Result<Value, ExprError> {
        match &expr.inner {
            Expr::Literal(literal) => Ok(Self::literal(literal)),
            Expr::Call(call) => self.call(call),
            Expr::Context(context) => self.walk(context),
            Expr::Identifier(name) => self
                .context
                .root(name.as_str().parse().unwrap_or(ContextName::Other)),
            Expr::Index(inner) => self.eval(inner),
            Expr::BinExpr(binary) => self.binary(binary),
            Expr::UnExpr {
                op: UnOp::Not,
                expr,
            } => Ok(Value::Bool(!self.eval(expr)?.truthy())),
            Expr::Star => Err(ExprError::Function {
                function: "*".into(),
                reason: "a `*` filter needs something before it".into(),
            }),
        }
    }

    /// A literal as a value.
    fn literal(literal: &Literal<'_>) -> Value {
        match literal {
            Literal::Number(number) => Value::Number(*number),
            Literal::String(text) => Value::Text(text.to_string()),
            Literal::Boolean(flag) => Value::Bool(*flag),
            Literal::Null => Value::Null,
        }
    }

    /// `&&`, `||` and the comparisons.
    fn binary(&self, binary: &BinExpr<'_>) -> Result<Value, ExprError> {
        let left = self.eval(&binary.lhs)?;
        match binary.op {
            BinOp::And if !left.truthy() => return Ok(left),
            BinOp::Or if left.truthy() => return Ok(left),
            BinOp::And | BinOp::Or => return self.eval(&binary.rhs),
            _ => {}
        }
        let right = self.eval(&binary.rhs)?;
        let order = left.ordering(&right);
        Ok(Value::Bool(match binary.op {
            BinOp::Eq => left.loosely_equals(&right),
            BinOp::Neq => !left.loosely_equals(&right),
            BinOp::Lt => order.is_some_and(std::cmp::Ordering::is_lt),
            BinOp::Le => order.is_some_and(std::cmp::Ordering::is_le),
            BinOp::Gt => order.is_some_and(std::cmp::Ordering::is_gt),
            BinOp::Ge => order.is_some_and(std::cmp::Ordering::is_ge),
            BinOp::And | BinOp::Or => false,
        }))
    }

    /// A context's value: its head, then each `.name`, `[index]` and `.*`.
    fn walk(&self, context: &Context<'_>) -> Result<Value, ExprError> {
        let mut parts = context.parts.iter();
        let Some(head) = parts.next() else {
            return Ok(Value::Null);
        };
        let first = match &head.inner {
            Expr::Identifier(name) => self
                .context
                .root(name.as_str().parse().unwrap_or(ContextName::Other))?,
            _ => self.eval(head)?,
        };
        let mut at = Walk {
            value: first,
            filtered: false,
        };
        for part in parts {
            at = self.step(at, part)?;
        }
        Ok(at.value)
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
        let key = match &part.inner {
            Expr::Identifier(name) => Value::Text(name.as_str().to_owned()),
            Expr::Index(inner) => self.eval(inner)?,
            _ => return Ok(at.cleared()),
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

    /// A walk that found nothing.
    fn cleared(self) -> Self {
        Self {
            value: Value::Null,
            ..self
        }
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
