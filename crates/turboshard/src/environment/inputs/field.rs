//! One input as a deserializer.

use std::str::FromStr;

use serde::de::{Deserializer, IntoDeserializer, Visitor};

use super::error::FieldError;
use super::{InputName, InputValue};

/// One input as a deserializer: strings as they are, numbers and bools parsed.
#[derive(Debug, Clone, Copy)]
pub(super) struct Field<'a> {
    /// The input's name, for errors.
    pub(super) name: &'a InputName,
    /// The input's text.
    pub(super) value: &'a InputValue,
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
