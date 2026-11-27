//! `toJSON`'s output: JSON with two-space indents.

use std::fmt::Write as _;

use super::number::NumberText;
use super::{Member, Value};

/// JSON being written with two-space indents.
#[derive(Default)]
struct Pretty {
    /// What has been written.
    out: String,
}

impl Value {
    /// The value as indented JSON, as `toJSON` prints it.
    pub(crate) fn pretty(&self) -> String {
        let mut pretty = Pretty::default();
        pretty.value(self, 0);
        pretty.out
    }
}

impl Pretty {
    /// Text as a JSON string literal.
    fn quote(text: &str) -> String {
        serde_json::to_string(text).unwrap_or_else(|_| "\"\"".to_owned())
    }

    /// A line break and the indent for `depth`, after a comma unless first.
    fn line(&mut self, depth: usize, first: bool) {
        self.out.push_str(if first { "" } else { "," });
        self.out.push('\n');
        self.out.push_str(&"  ".repeat(depth));
    }

    /// Writes `value` at `depth` levels of indent.
    fn value(&mut self, value: &Value, depth: usize) {
        match value {
            Value::Bool(flag) => self.out.push_str(&flag.to_string()),
            Value::Number(number) => self.number(*number),
            Value::Null => self.out.push_str("null"),
            Value::Text(text) => self.out.push_str(&Self::quote(text)),
            Value::Array(items) => self.items(items, depth),
            Value::Object(members) => self.members(members, depth),
        }
    }

    /// Writes a number, or `null` when it has no JSON form.
    fn number(&mut self, number: f64) {
        self.out.push_str(&if number.is_finite() {
            NumberText::render(number)
        } else {
            "null".to_owned()
        });
    }

    /// Writes a list.
    fn items(&mut self, items: &[Value], depth: usize) {
        if items.is_empty() {
            self.out.push_str("[]");
            return;
        }
        let inner = depth.saturating_add(1);
        self.out.push('[');
        for (n, item) in items.iter().enumerate() {
            self.line(inner, n == 0);
            self.value(item, inner);
        }
        self.line(depth, true);
        self.out.push(']');
    }

    /// Writes an object.
    fn members(&mut self, members: &[Member], depth: usize) {
        if members.is_empty() {
            self.out.push_str("{}");
            return;
        }
        let inner = depth.saturating_add(1);
        self.out.push('{');
        for (n, member) in members.iter().enumerate() {
            self.line(inner, n == 0);
            write!(self.out, "{}: ", Self::quote(&member.key)).ok();
            self.value(&member.value, inner);
        }
        self.line(depth, true);
        self.out.push('}');
    }
}
