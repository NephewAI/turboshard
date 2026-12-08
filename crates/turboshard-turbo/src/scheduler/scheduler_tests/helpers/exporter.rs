//! A capability readiness whose setups export one variable and one directory.

use std::collections::BTreeSet;

use turboshard_plan::{CapName, EnvVar};

use crate::scheduler::{CapabilityReadiness, ExportsFuture, SetupExports};

/// Setups that are ready at once and export `A=export` and the directory
/// `/exported`.
#[derive(Default)]
pub(crate) struct ExportingSetups;

impl CapabilityReadiness for ExportingSetups {
    fn wait_for_capabilities(
        &self,
        _needs: &BTreeSet<CapName>,
    ) -> ExportsFuture {
        let mut exports = SetupExports::default();
        exports.path.push("/exported".into());
        exports
            .env
            .insert(EnvVar::from("A"), String::from("export"));
        Box::pin(async move { Ok(exports) })
    }
}
