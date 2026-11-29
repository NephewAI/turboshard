//! The JSON Schema vocabulary the generator reads.

use serde::Deserialize;
use serde_json::Value;

/// A JSON Schema `type`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum SchemaKind {
    /// Text.
    String,
    /// A whole number.
    Integer,
    /// Any number.
    Number,
    /// True or false.
    Boolean,
    /// A list.
    Array,
    /// A map or a record.
    Object,
    /// Nothing.
    Null,
}

/// A JSON Schema integer `format`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum IntegerFormat {
    /// 0 to 255.
    Uint8,
    /// 0 to 65535.
    Uint16,
    /// 0 to 4294967295.
    Uint32,
    /// A signed 32-bit number.
    Int32,
    /// Anything else.
    #[serde(other)]
    Other,
}

/// A module property whose names Pkl checks against other keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum CheckedKey {
    /// Pools check their capabilities.
    Pools,
    /// Profiles check their pools.
    Profiles,
    /// Anything else.
    #[serde(other)]
    Neither,
}

impl CheckedKey {
    /// How a key is checked.
    pub(super) fn from_key(key: &str) -> Self {
        serde_json::from_value(Value::from(key)).unwrap_or(Self::Neither)
    }
}

impl SchemaKind {
    /// The schema's type, if it names one.
    pub(super) fn from_schema(schema: &Value) -> Option<Self> {
        serde_json::from_value(schema.get("type")?.clone()).ok()
    }
}

impl IntegerFormat {
    /// The schema's format.
    pub(super) fn from_schema(schema: &Value) -> Self {
        let format = schema.get("format").cloned().unwrap_or_default();
        serde_json::from_value(format).unwrap_or(Self::Other)
    }

    /// The format's lowest, highest and Pkl name.
    pub(super) fn to_range(self) -> (i64, i64, &'static str) {
        match self {
            Self::Uint8 => (0, 255, "UInt8"),
            Self::Uint16 => (0, 65_535, "UInt16"),
            Self::Uint32 => (0, 4_294_967_295, "UInt32"),
            Self::Int32 => (-2_147_483_648, 2_147_483_647, "Int32"),
            Self::Other => (i64::MIN, i64::MAX, "Int"),
        }
    }
}
