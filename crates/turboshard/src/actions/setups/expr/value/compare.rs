//! Equality and order with GitHub's coercions.

use std::cmp::Ordering;

use super::Value;

impl Value {
    /// `==` with GitHub's coercion: unlike kinds compare as numbers.
    pub(crate) fn loosely_equals(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Text(a), Self::Text(b)) => {
                a.to_uppercase() == b.to_uppercase()
            }
            (Self::Array(_) | Self::Object(_), _) => self == other,
            (_, Self::Array(_) | Self::Object(_)) => false,
            (Self::Null, Self::Null) => true,
            (Self::Bool(a), Self::Bool(b)) => a == b,
            _ => {
                self.number().partial_cmp(&other.number())
                    == Some(Ordering::Equal)
            }
        }
    }

    /// The order of two values for `<` and `>`, none when they don't compare.
    pub(crate) fn ordering(&self, other: &Self) -> Option<Ordering> {
        match (self, other) {
            (Self::Text(a), Self::Text(b)) => {
                Some(a.to_uppercase().cmp(&b.to_uppercase()))
            }
            (a, b) if a.scalar() && b.scalar() => {
                a.number().partial_cmp(&b.number())
            }
            _ => None,
        }
    }
}
