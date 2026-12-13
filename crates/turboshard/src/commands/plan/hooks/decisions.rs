//! The decision keys that the hooks write: `fail`, `skip`, `defer` and
//! `defer-to`.

use std::collections::BTreeMap;

use turboshard_plan::RunId;
use turboshard_setups::protocol::EntryName;

use super::answer::HookVerdict;
use super::error::HookError;
use super::plan_stop::PlanStop;

/// The decision keys that the hooks wrote, each `None` when unset or empty.
pub(super) struct Decisions {
    /// The `fail` key.
    fail: Option<String>,
    /// The `skip` key.
    skip: Option<String>,
    /// The `defer` key.
    defer: Option<String>,
    /// The `defer-to` key.
    defer_to: Option<String>,
}

impl Decisions {
    /// Removes the decision keys from the outputs, whatever their case.
    pub(super) fn take_from(outputs: &mut BTreeMap<EntryName, String>) -> Self {
        let mut take = |key: &str| {
            let spelled = outputs
                .keys()
                .find(|name| name.as_ref().eq_ignore_ascii_case(key))
                .cloned();
            let given = spelled.and_then(|name| outputs.remove(&name));
            given.filter(|value| !value.is_empty())
        };
        Self {
            fail: take("fail"),
            skip: take("skip"),
            defer: take("defer"),
            defer_to: take("defer-to"),
        }
    }

    /// Fails with the reason of `fail`, when it is set.
    pub(super) fn refuse_fail(&self) -> Result<(), HookError> {
        let failed = self.fail.clone().map(HookError::Failed);
        failed.map_or(Ok(()), Err)
    }

    /// Reads `defer-to` as a run id.
    pub(super) fn read_defer_to(&self) -> Result<Option<RunId>, HookError> {
        self.defer_to
            .as_ref()
            .map(|text| {
                let parsed = text.parse::<u64>();
                parsed
                    .map(RunId)
                    .map_err(|_| HookError::NotARunId(text.clone()))
            })
            .transpose()
    }

    /// Reads `skip` and then `defer` as the verdict.
    pub(super) fn read_verdict(self) -> HookVerdict {
        let stop = self
            .skip
            .map(PlanStop::Skip)
            .or_else(|| self.defer.map(PlanStop::Defer));
        stop.map_or(HookVerdict::Proceed, HookVerdict::Stop)
    }
}
