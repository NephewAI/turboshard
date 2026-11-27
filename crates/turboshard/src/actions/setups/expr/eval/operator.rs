//! The binary operators an expression can use.

use std::cmp::Ordering;

use github_actions_expressions::op::BinOp;

use super::Value;

/// A binary operator: a short-circuit or a comparison.
#[derive(Debug, Clone, Copy)]
pub(super) enum Operator {
    /// `&&`.
    And,
    /// `||`.
    Or,
    /// A comparison of two values.
    Compare(Comparison),
}

/// A comparison of two evaluated values.
#[derive(Debug, Clone, Copy)]
pub(super) enum Comparison {
    /// `==`.
    Eq,
    /// `!=`.
    Neq,
    /// `<`.
    Lt,
    /// `<=`.
    Le,
    /// `>`.
    Gt,
    /// `>=`.
    Ge,
}

impl From<&BinOp> for Operator {
    fn from(op: &BinOp) -> Self {
        match op {
            BinOp::And => Self::And,
            BinOp::Or => Self::Or,
            BinOp::Eq => Self::Compare(Comparison::Eq),
            BinOp::Neq => Self::Compare(Comparison::Neq),
            BinOp::Lt => Self::Compare(Comparison::Lt),
            BinOp::Le => Self::Compare(Comparison::Le),
            BinOp::Gt => Self::Compare(Comparison::Gt),
            BinOp::Ge => Self::Compare(Comparison::Ge),
        }
    }
}

impl Comparison {
    /// Whether the comparison holds between `left` and `right`.
    pub(super) fn holds(self, left: &Value, right: &Value) -> bool {
        let order = left.ordering(right);
        match self {
            Self::Eq => left.loosely_equals(right),
            Self::Neq => !left.loosely_equals(right),
            Self::Lt => order.is_some_and(Ordering::is_lt),
            Self::Le => order.is_some_and(Ordering::is_le),
            Self::Gt => order.is_some_and(Ordering::is_gt),
            Self::Ge => order.is_some_and(Ordering::is_ge),
        }
    }
}
