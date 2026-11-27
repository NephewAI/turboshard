//! Reaching into arrays and objects.

use super::Value;

impl Value {
    /// The member `key` of an object, ignoring case; null otherwise.
    pub(crate) fn get(&self, key: &str) -> Self {
        match self {
            Self::Object(members) => members
                .iter()
                .find(|member| member.key.eq_ignore_ascii_case(key))
                .map_or(Self::Null, |member| member.value.clone()),
            _ => Self::Null,
        }
    }

    /// The item `index` of an array, or the member of that name of an object.
    pub(crate) fn at(&self, index: &Self) -> Self {
        match (self, index) {
            (Self::Array(items), Self::Number(n)) if *n >= 0.0 => {
                items.get(Self::position(*n)).cloned().unwrap_or_default()
            }
            (Self::Array(_), _) | (_, Self::Number(_)) => Self::Null,
            (_, key) => self.get(&key.render()),
        }
    }

    /// A non-negative whole number as a list position; too large is past the end.
    fn position(number: f64) -> usize {
        format!("{:.0}", number.trunc())
            .parse()
            .unwrap_or(usize::MAX)
    }

    /// The values `*` stands for: an object's members or an array's items.
    pub(crate) fn each(&self) -> Vec<Self> {
        match self {
            Self::Array(items) => items.as_ref().clone(),
            Self::Object(members) => {
                members.iter().map(|m| m.value.clone()).collect()
            }
            _ => Vec::new(),
        }
    }
}
