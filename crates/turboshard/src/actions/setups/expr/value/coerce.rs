//! Reading a value as a truth, a number or text.

use super::Value;
use super::number::NumberText;

impl Value {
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
            Self::Text(text) => NumberText::parse(text),
            Self::Array(_) | Self::Object(_) => f64::NAN,
        }
    }

    /// Whether the value is null, a boolean, a number or text.
    pub(super) fn scalar(&self) -> bool {
        !matches!(self, Self::Array(_) | Self::Object(_))
    }

    /// The text a value becomes in a string: `Array` and `Object` for the rest.
    pub(crate) fn render(&self) -> String {
        match self {
            Self::Null => String::new(),
            Self::Bool(flag) => flag.to_string(),
            Self::Number(number) => NumberText::render(*number),
            Self::Text(text) => text.clone(),
            Self::Array(_) => "Array".to_owned(),
            Self::Object(_) => "Object".to_owned(),
        }
    }
}
