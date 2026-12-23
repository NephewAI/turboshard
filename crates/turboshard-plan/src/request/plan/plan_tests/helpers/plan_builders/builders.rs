//! Builders that vary a request: other selection, deferral, weights and
//! overlays.

use std::collections::BTreeMap;
use std::time::Duration;

use super::parts::Runs;
use crate::names::OverlayName;
use crate::request::cache::{CacheForce, OtherPlan};
use crate::request::overlay::EnvOverlay;
use crate::request::plan::PlanRequest;
use crate::rules::batch::BatchRules;
use crate::rules::select::{SelectRun, SelectSettings, UncacheableRule};
use crate::rules::weights::WeightRules;
use crate::shards::plan::ShardPlan;
use crate::tasks::input::{ListingStatus, TaskKey, TurboTask};
use crate::tasks::tag::TaskTag;

impl PlanRequest {
    /// Returns the request with one selection rule and with no force, sampling
    /// or deferral.
    pub(crate) fn with_selection(
        &self,
        run: SelectRun,
        rule: UncacheableRule,
    ) -> Self {
        let selection = SelectSettings {
            run,
            uncacheable: rule,
        };
        let defer_to = None;
        Self {
            selection,
            force: CacheForce::Off,
            defer_to,
            ..self.clone()
        }
    }

    /// Returns the request with every task listed and every planned task kept.
    pub(crate) fn keeping_every_task(&self) -> Self {
        let listed = |_: &TaskKey, task| TurboTask {
            listing: ListingStatus::Listed,
            ..task
        };
        Self {
            tasks: self.tasks.clone().map_tasks(listed),
            ..self.with_selection(SelectRun::All, UncacheableRule::Always)
        }
    }

    /// Returns a copy that defers to a run with the plan's tasks that `picks`
    /// chooses.
    pub(crate) fn with_deferral(
        &self,
        before: &ShardPlan,
        picks: &[bool],
    ) -> (Self, Runs) {
        let chosen = before.tasks.iter().zip(picks.iter().cycle());
        let runs: Runs = chosen
            .filter(|(_, picked)| **picked)
            .filter_map(|(task, _)| Some((task.id.clone(), task.hash.clone()?)))
            .collect();
        let defer_to = Some(OtherPlan { runs: runs.clone() });
        (
            Self {
                defer_to,
                ..self.clone()
            },
            runs,
        )
    }

    /// Returns the request without `defer-to`.
    pub(crate) fn without_defer(&self) -> Self {
        Self {
            defer_to: None,
            ..self.clone()
        }
    }

    /// Returns the request with default weights at `seconds` and with no
    /// batches, recordings or max.
    pub(crate) fn weigh_all_at(&self, seconds: Duration) -> Self {
        let weights = WeightRules {
            fallback: Vec::new(),
            default_seconds: seconds,
        };
        Self {
            weights,
            batch: BatchRules::default(),
            durations: BTreeMap::new(),
            max: None,
            ..self.clone()
        }
    }

    /// Returns the request with a task that has one `env:` tag and with no
    /// overlay of that name.
    pub(crate) fn tagged_env(&self, overlay: &OverlayName) -> Self {
        let tags = vec![TaskTag::Env(overlay.clone())];
        let tagged = |_: &TaskKey, task| TurboTask {
            tags: tags.clone(),
            package_tags: Vec::new(),
            pass_through_env: Vec::new(),
            outputs: Vec::new(),
            ..task
        };
        let mut request = Self {
            tasks: self.tasks.clone().map_tasks(tagged),
            ..self.clone()
        };
        request.overlays.remove(overlay);
        request
    }

    /// Returns the request with an overlay of this name.
    pub(crate) fn with_overlay(
        &self,
        name: &OverlayName,
        overlay: EnvOverlay,
    ) -> Self {
        let mut request = self.clone();
        request.overlays.insert(name.clone(), overlay);
        request
    }
}
