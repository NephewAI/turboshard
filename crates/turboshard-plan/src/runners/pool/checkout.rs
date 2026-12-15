//! The [`PoolCheckout`] type: how much of the repository a pool's shards check
//! out.

use bolero_generator::TypeGenerator;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// # Pool Checkout
///
/// How much of the repository a shard job on the pool checks out when the
/// config turns sparse checkouts on. It is the pool's `checkout` key.
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(rename_all = "kebab-case")]
pub enum PoolCheckout {
    /// The job checks out only what its tasks read.
    #[default]
    Sparse,
    /// The job checks out the whole repository, as on persistent runners that a
    /// sparse checkout would leave to start over.
    Full,
}
