//! The task names the config lists.

use std::collections::BTreeSet;

use turborepo_query_api::QueryTaskId;
use turboshard_plan::ListingStatus;

use super::LoadOptions;

/// The names the config lists.
pub(super) struct Listed(BTreeSet<String>);

impl Listed {
    /// The names `options` lists.
    pub(super) fn of(options: &LoadOptions) -> Self {
        let names = options.tasks.iter().map(|task| task.as_ref().to_owned());
        Self(names.collect())
    }

    /// Whether the config names the task.
    pub(super) fn listing(&self, id: &QueryTaskId) -> ListingStatus {
        let (package, task) = (&id.package, &id.task);
        let qualified = format!("{package}#{task}");
        if self.0.contains(task) || self.0.contains(&qualified) {
            ListingStatus::Listed
        } else {
            ListingStatus::Unlisted
        }
    }
}
