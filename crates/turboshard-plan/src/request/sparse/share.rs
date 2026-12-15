//! The [`PackageShare`] type: how much of the workspace a sparse set may hold.

use bolero_generator::TypeGenerator;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::names::InputText;

/// # Package Share
///
/// The largest share of the workspace's packages, in whole percent from 1 to
/// 100, that a shard's sparse set may cover. A shard whose set covers more
/// checks out the whole repository, because the set saves little.
///
/// # Examples
///
/// ```
/// use turboshard_plan::PackageShare;
///
/// assert!(PackageShare::try_from(50).is_ok());
/// assert!(PackageShare::try_from(0).is_err());
/// assert!(PackageShare::try_from(101).is_err());
/// assert_eq!(u8::from(PackageShare::default()), 50);
/// ```
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(try_from = "u8", into = "u8")]
#[schemars(with = "u8")]
pub struct PackageShare(#[generator(1u8..=100)] u8);

/// # Invalid Package Share Error
///
/// The error for a share that is not from 1 to 100 percent.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("a package share must be from 1 to 100 percent, not {0}")]
pub struct PackageShareError(pub InputText);

impl TryFrom<u8> for PackageShare {
    type Error = PackageShareError;

    fn try_from(percent: u8) -> Result<Self, Self::Error> {
        (1..=100)
            .contains(&percent)
            .then_some(Self(percent))
            .ok_or_else(|| PackageShareError(percent.to_string().into()))
    }
}

impl From<PackageShare> for u8 {
    fn from(share: PackageShare) -> Self {
        share.0
    }
}

impl Default for PackageShare {
    fn default() -> Self {
        Self(50)
    }
}

impl PackageShare {
    /// The share of every package, which no set exceeds.
    pub const WHOLE: Self = Self(100);

    /// Returns whether `covered` of `total` packages is more than this share.
    pub(crate) fn is_exceeded_by(self, covered: usize, total: usize) -> bool {
        covered.saturating_mul(100) > total.saturating_mul(usize::from(self.0))
    }
}
