//! Walking a parsed expression to a value.

mod operator;
mod walk;

use github_actions_expressions::{
    Expr, SpannedExpr,
    literal::Literal,
    op::{BinExpr, UnOp},
};

use operator::Operator;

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
        match Operator::from(&binary.op) {
            Operator::And if left.truthy() => self.eval(&binary.rhs),
            Operator::Or if !left.truthy() => self.eval(&binary.rhs),
            Operator::And | Operator::Or => Ok(left),
            Operator::Compare(comparison) => {
                let right = self.eval(&binary.rhs)?;
                Ok(Value::Bool(comparison.holds(&left, &right)))
            }
        }
    }
}
