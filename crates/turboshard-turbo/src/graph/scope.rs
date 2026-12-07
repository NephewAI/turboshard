//! The scope of a run: which task names the config lists and which packages the
//! diff affects.

use std::collections::BTreeSet;

use turborepo_query_api::{QueryRun, QueryTaskId};
use turborepo_run::Run;
use turboshard_plan::{AffectedScope, ListingStatus};

use super::LoadOptions;
use crate::TurboError;

/// The scope that records what the config and the git diff say about which
/// tasks belong in the run.
pub(super) struct RunScope {
    /// The task names the config lists, bare or qualified as `package#task`.
    listed: BTreeSet<String>,
    /// The packages the diff affects; `None` when there is no affected base.
    affected: Option<BTreeSet<String>>,
}

impl RunScope {
    /// Reads the listed names from the options and the packages affected since
    /// the base from turbo.
    pub(super) fn from_selection(
        run: &Run,
        options: &LoadOptions,
    ) -> Result<Self, TurboError> {
        let affected = options
            .affected_base
            .as_ref()
            .map(|base| {
                let base = Some(base.as_str().to_owned());
                run.calculate_affected_packages(base, None)
                    .map_err(turborepo_query_api::Error::from)
            })
            .transpose()?;
        let names = options.tasks.iter().map(ToOwned::to_owned);
        Ok(Self {
            listed: names.collect(),
            affected: affected.map(|packages| {
                packages.keys().map(ToString::to_string).collect()
            }),
        })
    }

    /// Reports whether the config lists the task by bare or qualified name.
    pub(super) fn listing_status(&self, id: &QueryTaskId) -> ListingStatus {
        let qualified = format!("{}#{}", id.package, id.task);
        if self.listed.contains(&id.task) || self.listed.contains(&qualified) {
            ListingStatus::Listed
        } else {
            ListingStatus::Unlisted
        }
    }

    /// Reports whether the package is affected; every package is when there is
    /// no affected base.
    pub(super) fn affected_scope(&self, package: &str) -> AffectedScope {
        match &self.affected {
            Some(packages) if !packages.contains(package) => {
                AffectedScope::Unaffected
            }
            _ => AffectedScope::Affected,
        }
    }
}
