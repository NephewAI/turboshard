//! Values an expression computes, with GitHub's coercions.

mod access;
mod coerce;
mod compare;
mod number;
mod pretty;

use std::sync::Arc;

/// A named member of an object.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Member {
    /// The key, matched without regard to case.
    pub(crate) key: String,
    /// The value.
    pub(crate) value: Value,
}

/// What an expression, a context or a JSON document holds.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) enum Value {
    /// `null`, and what a missing property reads as.
    #[default]
    Null,
    /// `true` or `false`.
    Bool(bool),
    /// A number, always a double as in GitHub's.
    Number(f64),
    /// Text.
    Text(String),
    /// A list, cheap to clone.
    Array(Arc<Vec<Value>>),
    /// Members in order, cheap to clone.
    Object(Arc<Vec<Member>>),
}

impl Value {
    /// An object from `(key, value)` pairs.
    pub(crate) fn object<K: Into<String>>(
        members: impl IntoIterator<Item = (K, Self)>,
    ) -> Self {
        Self::Object(Arc::new(
            members
                .into_iter()
                .map(|(key, value)| Member {
                    key: key.into(),
                    value,
                })
                .collect(),
        ))
    }

    /// Text from anything that prints.
    pub(crate) fn text<T: ToString + ?Sized>(text: &T) -> Self {
        Self::Text(text.to_string())
    }

    /// An array.
    pub(crate) fn array(items: Vec<Self>) -> Self {
        Self::Array(Arc::new(items))
    }

    /// The text of a value that may be missing; null when it is.
    pub(crate) fn shown<T: ToString>(value: Option<&T>) -> Self {
        value.map_or(Self::Null, |value| Self::Text(value.to_string()))
    }

    /// The object with `key` set, replacing a member of that name.
    pub(crate) fn with(&self, key: &str, value: Self) -> Self {
        let mut members = match self {
            Self::Object(members) => members.as_ref().clone(),
            _ => Vec::new(),
        };
        match members.iter_mut().find(|m| m.key.eq_ignore_ascii_case(key)) {
            Some(member) => member.value = value,
            None => members.push(Member {
                key: key.to_owned(),
                value,
            }),
        }
        Self::Object(Arc::new(members))
    }

    /// The value as JSON would hold it.
    pub(crate) fn from_json(json: &serde_json::Value) -> Self {
        match json {
            serde_json::Value::Null => Self::Null,
            serde_json::Value::Bool(flag) => Self::Bool(*flag),
            serde_json::Value::Number(number) => {
                Self::Number(number.as_f64().unwrap_or(f64::NAN))
            }
            serde_json::Value::String(text) => Self::Text(text.clone()),
            serde_json::Value::Array(items) => {
                Self::array(items.iter().map(Self::from_json).collect())
            }
            serde_json::Value::Object(members) => Self::object(
                members
                    .iter()
                    .map(|(k, v)| (k.as_str(), Self::from_json(v))),
            ),
        }
    }
}
