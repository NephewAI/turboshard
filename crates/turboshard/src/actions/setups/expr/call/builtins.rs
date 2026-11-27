//! The functions that act on values alone.

use super::Value;

/// The functions that test, join and choose among values.
pub(super) struct Builtins;

/// Which end of the text `startsWith` or `endsWith` looks at.
#[derive(Debug, Clone, Copy)]
pub(super) enum Affix {
    /// `startsWith`.
    Start,
    /// `endsWith`.
    End,
}

impl Builtins {
    /// `contains`: an item of a list, or a substring ignoring case.
    pub(super) fn contains(search: &Value, item: &Value) -> bool {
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
    pub(super) fn affixed(text: &Value, affix: &Value, end: Affix) -> bool {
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
    pub(super) fn join(items: &Value, separator: &str) -> Value {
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
    pub(super) fn case(branches: &[Value]) -> Value {
        let (pairs, rest) = branches.as_chunks::<2>();
        let held = pairs.iter().find(|[condition, _]| condition.truthy());
        match held {
            Some([_, value]) => value.clone(),
            None => rest.first().cloned().unwrap_or_default(),
        }
    }
}
