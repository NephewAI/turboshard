//! The `checkout-set` command, which gives a shard job the files to check out
//! before the checkout exists.

use super::CheckoutWorkspace;
use super::inputs::CheckoutSetInputs;
use crate::environment::ProcessEnvironment;
use turboshard_setups::protocol::ActionOutput;

impl CheckoutSetInputs {
    /// # Write Checkout Set
    ///
    /// Reads the shard's entry from the stored plan and sets the `sparse`
    /// output to its patterns, one per line; it is empty for a full checkout.
    /// It needs the cache's `TURBO_*` variables and no repository files.
    pub async fn write_checkout_set(
        &self,
        environment: &ProcessEnvironment,
    ) -> eyre::Result<()> {
        let workspace = CheckoutWorkspace::try_from(environment)?;
        let entry = environment
            .read_shard_entry(&self.shard.0, workspace.temp)
            .await?;
        let mut protocol = environment.files.open_protocol()?;
        Ok(protocol.set_output(ActionOutput::Sparse, &entry.sparse)?)
    }
}
