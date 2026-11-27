//! Values an expression computes, with GitHub's coercions.

use std::cmp::Ordering;
use std::fmt::Write as _;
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

    /// Whether the value counts as true: not false, 0, NaN, empty text or null.
    pub(crate) fn truthy(&self) -> bool {
        match self {
            Self::Null => false,
            Self::Bool(flag) => *flag,
            Self::Number(number) => *number != 0.0 && !number.is_nan(),
            Self::Text(text) => !text.is_empty(),
            Self::Array(_) | Self::Object(_) => true,
        }
    }

    /// The value as a number: null 0, booleans 0 or 1, text parsed, else NaN.
    pub(crate) fn number(&self) -> f64 {
        match self {
            Self::Null => 0.0,
            Self::Bool(flag) => f64::from(u8::from(*flag)),
            Self::Number(number) => *number,
            Self::Text(text) => Self::parse_number(text),
            Self::Array(_) | Self::Object(_) => f64::NAN,
        }
    }

    /// Text as a number the way GitHub reads it; NaN when it isn't one.
    fn parse_number(text: &str) -> f64 {
        let text = text.trim();
        if text.is_empty() {
            return 0.0;
        }
        let (sign, digits) = match text.strip_prefix('-') {
            Some(rest) => (-1.0, rest),
            None => (1.0, text.strip_prefix('+').unwrap_or(text)),
        };
        let radix = |prefix: &str, radix: u32| {
            digits
                .strip_prefix(prefix)
                .map(|rest| u32::from_str_radix(rest, radix))
        };
        let magnitude = if digits.eq_ignore_ascii_case("Infinity") {
            f64::INFINITY
        } else if let Some(parsed) = radix("0x", 16).or_else(|| radix("0o", 8))
        {
            parsed.map_or(f64::NAN, f64::from)
        } else if digits.chars().all(|c| "0123456789.eE+-".contains(c)) {
            digits.parse().unwrap_or(f64::NAN)
        } else {
            f64::NAN
        };
        sign * magnitude
    }

    /// Whether the value is null, a boolean, a number or text.
    fn scalar(&self) -> bool {
        !matches!(self, Self::Array(_) | Self::Object(_))
    }

    /// The text a value becomes in a string: `Array` and `Object` for the rest.
    pub(crate) fn render(&self) -> String {
        match self {
            Self::Null => String::new(),
            Self::Bool(flag) => flag.to_string(),
            Self::Number(number) => Self::number_text(*number),
            Self::Text(text) => text.clone(),
            Self::Array(_) => "Array".to_owned(),
            Self::Object(_) => "Object".to_owned(),
        }
    }

    /// A number as .NET prints it: whole numbers bare, large and small in `E` form.
    pub(crate) fn number_text(number: f64) -> String {
        if number.is_nan() {
            return "NaN".to_owned();
        }
        if number.is_infinite() {
            let sign = if number < 0.0 { "-" } else { "" };
            return format!("{sign}Infinity");
        }
        let magnitude = number.abs();
        if magnitude != 0.0 && !(1e-5..1e15).contains(&magnitude) {
            return Self::exponent_text(number);
        }
        let text = format!("{number}");
        text.strip_suffix(".0").map_or(text.clone(), str::to_owned)
    }

    /// `1.5E+20` for a number Rust prints as `1.5e20`.
    fn exponent_text(number: f64) -> String {
        let text = format!("{number:e}");
        let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
        let (sign, digits) = match exponent.strip_prefix('-') {
            Some(rest) => ('-', rest),
            None => ('+', exponent),
        };
        format!("{mantissa}E{sign}{digits:0>2}")
    }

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

    /// The value as indented JSON, as `toJSON` prints it.
    pub(crate) fn pretty(&self) -> String {
        let mut pretty = Pretty::default();
        pretty.value(self, 0);
        pretty.out
    }
}

/// JSON being written with two-space indents.
#[derive(Default)]
struct Pretty {
    /// What has been written.
    out: String,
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
            Value::Number(n) if n.is_finite() => {
                self.out.push_str(&Value::number_text(*n));
            }
            Value::Null | Value::Number(_) => self.out.push_str("null"),
            Value::Text(text) => self.out.push_str(&Self::quote(text)),
            Value::Array(items) if items.is_empty() => self.out.push_str("[]"),
            Value::Object(members) if members.is_empty() => {
                self.out.push_str("{}");
            }
            Value::Array(items) => self.items(items, depth),
            Value::Object(members) => self.members(members, depth),
        }
    }

    /// Writes a non-empty list.
    fn items(&mut self, items: &[Value], depth: usize) {
        let inner = depth.saturating_add(1);
        self.out.push('[');
        for (n, item) in items.iter().enumerate() {
            self.line(inner, n == 0);
            self.value(item, inner);
        }
        self.line(depth, true);
        self.out.push(']');
    }

    /// Writes a non-empty object.
    fn members(&mut self, members: &[Member], depth: usize) {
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

impl Value {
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
}

impl Value {
    /// The text of a value that may be missing; null when it is.
    pub(crate) fn shown<T: ToString>(value: Option<&T>) -> Self {
        value.map_or(Self::Null, |value| Self::Text(value.to_string()))
    }
}
