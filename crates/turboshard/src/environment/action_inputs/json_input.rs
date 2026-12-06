//! An input holding JSON.

use serde::de::{self, DeserializeOwned, Deserializer};

/// An input holding JSON, such as `toJSON(needs)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonInput<T>(pub T);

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
