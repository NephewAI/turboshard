//! The action's `INPUT_*` variables, parsed into each command's inputs.

use std::collections::BTreeMap;
use std::str::FromStr;

use serde::de::value::MapDeserializer;
use serde::de::{
    self, DeserializeOwned, Deserializer, IntoDeserializer, Visitor,
};

use crate::actions::protocol::Message;
use crate::exit::{Classified, Exit};

text_type!(
    /// An input's name, lower-case with its hyphens, as in `defer-to`.
    InputName
);

text_type!(
    /// An input's value, as the runner set it.
    InputValue
);

/// The action's inputs, by name.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Inputs(BTreeMap<InputName, InputValue>);

/// An input that doesn't read, or a command that doesn't exist.
#[derive(Debug, thiserror::Error)]
pub enum InputError {
    /// An input's value doesn't parse into its field.
    #[error("the action's inputs don't parse")]
    Invalid(#[from] FieldError),
    /// The `command` input is empty or absent.
    #[error("no `command` input: set `command:` to plan, run, gate or install")]
    NoCommand,
    /// The `command` input names no command.
    #[error(
        "unknown command `{given}`: set `command:` to plan, run, gate or install"
    )]
    UnknownCommand {
        /// What the input held.
        given: InputValue,
    },
}

/// One input's value that doesn't parse, with its name when known.
#[derive(Debug, thiserror::Error)]
pub enum FieldError {
    /// A message from serde, before the input is known.
    #[error("{message}")]
    Custom {
        /// What serde said.
        message: Message,
    },
    /// A message from serde about the input named.
    #[error("input `{input}`: {message}")]
    At {
        /// The input that failed.
        input: InputName,
        /// What serde said.
        message: Message,
    },
}

/// An input holding JSON, such as `toJSON(needs)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonInput<T>(pub T);

impl FromIterator<(InputName, InputValue)> for Inputs {
    fn from_iter<I: IntoIterator<Item = (InputName, InputValue)>>(
        pairs: I,
    ) -> Self {
        Self(pairs.into_iter().collect())
    }
}

impl Inputs {
    /// These inputs with `other`'s non-empty values on top.
    #[must_use]
    pub fn overlaid(mut self, other: Self) -> Self {
        let filled = other
            .0
            .into_iter()
            .filter(|(_, value)| !value.as_ref().is_empty());
        self.0.extend(filled);
        self
    }

    /// The value of the input named, if the runner set one.
    #[must_use]
    pub fn get(&self, name: &InputName) -> Option<&InputValue> {
        self.0.get(name)
    }

    /// Reads every input into a command's inputs struct, fields in kebab-case.
    ///
    /// # Examples
    ///
    /// ```
    /// use serde::Deserialize;
    /// use turboshard::environment::{InputName, InputValue, Inputs};
    ///
    /// #[derive(Deserialize)]
    /// #[serde(rename_all = "kebab-case")]
    /// struct Example {
    ///     defer_to: Option<u64>,
    ///     force: bool,
    /// }
    ///
    /// let pairs = [("defer-to", "45"), ("force", "true")];
    /// let inputs: Inputs = pairs
    ///     .into_iter()
    ///     .map(|(name, value)| (InputName::from(name), InputValue::from(value)))
    ///     .collect();
    /// let example: Example = inputs.parse().unwrap();
    /// assert_eq!(example.defer_to, Some(45));
    /// assert!(example.force);
    /// ```
    pub fn parse<T: DeserializeOwned>(&self) -> Result<T, InputError> {
        let fields = self
            .0
            .iter()
            .map(|(name, value)| (name.as_ref(), Field { name, value }));
        Ok(T::deserialize(MapDeserializer::<_, FieldError>::new(
            fields,
        ))?)
    }
}

impl FieldError {
    /// The same error, naming the input it came from.
    fn at(self, input: &InputName) -> Self {
        match self {
            Self::Custom { message } => Self::At {
                input: input.clone(),
                message,
            },
            at @ Self::At { .. } => at,
        }
    }

    /// A parse failure of one input.
    fn parse(input: &InputName, error: &impl std::fmt::Display) -> Self {
        Self::At {
            input: input.clone(),
            message: Message::from(error.to_string()),
        }
    }
}

impl de::Error for FieldError {
    fn custom<T: std::fmt::Display>(message: T) -> Self {
        Self::Custom {
            message: Message::from(message.to_string()),
        }
    }
}

impl<'de, T: DeserializeOwned> de::Deserialize<'de> for JsonInput<T> {
    fn deserialize<D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Self, D::Error> {
        let text = <String as de::Deserialize>::deserialize(deserializer)?;
        serde_json::from_str(&text)
            .map(Self)
            .map_err(de::Error::custom)
    }
}

/// One input as a deserializer: strings as they are, numbers and bools parsed.
#[derive(Debug, Clone, Copy)]
struct Field<'a> {
    /// The input's name, for errors.
    name: &'a InputName,
    /// The input's text.
    value: &'a InputValue,
}

/// Defines the `Deserializer` methods that parse the text as a primitive.
macro_rules! parsed {
    ($($method:ident, $visit:ident, $ty:ty;)*) => {$(
        fn $method<V: Visitor<'de>>(
            self,
            visitor: V,
        ) -> Result<V::Value, FieldError> {
            let parsed = self.parse::<$ty>(self.value.as_ref())?;
            visitor.$visit(parsed).map_err(|e: FieldError| e.at(self.name))
        }
    )*};
}

impl Field<'_> {
    /// The trimmed text parsed as a primitive.
    fn parse<T: FromStr>(&self, text: &str) -> Result<T, FieldError>
    where
        T::Err: std::fmt::Display,
    {
        let parsed = text.trim().parse::<T>();
        parsed.map_err(|error| FieldError::parse(self.name, &error))
    }
}

impl IntoDeserializer<'_, FieldError> for Field<'_> {
    type Deserializer = Self;

    fn into_deserializer(self) -> Self {
        self
    }
}

impl<'de> Deserializer<'de> for Field<'_> {
    type Error = FieldError;

    fn deserialize_any<V: Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, FieldError> {
        visitor
            .visit_str(self.value.as_ref())
            .map_err(|error: FieldError| error.at(self.name))
    }

    fn deserialize_option<V: Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, FieldError> {
        if self.value.as_ref().trim().is_empty() {
            return visitor.visit_none();
        }
        visitor.visit_some(self)
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, FieldError> {
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, FieldError> {
        let text = IntoDeserializer::<FieldError>::into_deserializer(
            self.value.as_ref(),
        );
        visitor
            .visit_enum(text)
            .map_err(|error| error.at(self.name))
    }

    fn deserialize_bool<V: Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, FieldError> {
        let lowered = self.value.as_ref().to_ascii_lowercase();
        let parsed = self.parse::<bool>(&lowered)?;
        visitor
            .visit_bool(parsed)
            .map_err(|error: FieldError| error.at(self.name))
    }

    parsed! {
        deserialize_i8, visit_i8, i8;
        deserialize_i16, visit_i16, i16;
        deserialize_i32, visit_i32, i32;
        deserialize_i64, visit_i64, i64;
        deserialize_u8, visit_u8, u8;
        deserialize_u16, visit_u16, u16;
        deserialize_u32, visit_u32, u32;
        deserialize_u64, visit_u64, u64;
        deserialize_f32, visit_f32, f32;
        deserialize_f64, visit_f64, f64;
    }

    serde::forward_to_deserialize_any! {
        char str string bytes byte_buf unit unit_struct seq tuple
        tuple_struct map struct identifier ignored_any
    }
}

impl Classified for InputError {
    fn exit(&self) -> Exit {
        Exit::Config
    }
}

impl std::fmt::Debug for Inputs {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_set().entries(self.0.keys()).finish()
    }
}
