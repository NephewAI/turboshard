//! The task names the config lists and the packages the run affects.

use std::collections::BTreeSet;

use turborepo_query_api::{QueryRun, QueryTaskId};
use turborepo_run::Run;
use turboshard_plan::{AffectedScope, ListingStatus};

use super::LoadOptions;
use crate::TurboError;

/// What the config and the diff say about which tasks belong.
pub(super) struct RunScope {
    /// The names the config lists.
    listed: BTreeSet<String>,
    /// The packages in the affected scope, when there is a base.
    affected: Option<BTreeSet<String>>,
}

impl RunScope {
    /// The listed names, and the packages affected since the base.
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

    /// Whether the config names the task.
    pub(super) fn listing_status(&self, id: &QueryTaskId) -> ListingStatus {
        let qualified = format!("{}#{}", id.package, id.task);
        if self.listed.contains(&id.task) || self.listed.contains(&qualified) {
            ListingStatus::Listed
        } else {
            ListingStatus::Unlisted
        }
    }

    /// Whether the package is in the affected scope, when there is one.
    pub(super) fn affected_scope(&self, package: &str) -> AffectedScope {
        match &self.affected {
            Some(packages) if !packages.contains(package) => {
                AffectedScope::Unaffected
            }
            _ => AffectedScope::Affected,
        }
    }
}
