//! A capability on the wire: its raw form, read and written.

use serde::de;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::Capability;
use super::raw::RawCapability;

impl Serialize for Capability {
    fn serialize<S: Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        RawCapability::from(self).serialize(out)
    }
}

impl<'de> Deserialize<'de> for Capability {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        let raw = RawCapability::deserialize(de)?;
        Self::try_from(raw).map_err(de::Error::custom)
    }
}
