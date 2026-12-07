//! The wrapper type for an action input whose value is JSON text.

use serde::de::{self, DeserializeOwned, Deserializer};

/// # JSON Input
///
/// An action input whose text is JSON, such as the output of `toJSON(needs)`,
/// parsed into `T` when deserialized.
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
