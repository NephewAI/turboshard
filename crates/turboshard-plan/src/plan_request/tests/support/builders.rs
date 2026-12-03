//! Variations on a request: other selection, deferral, weights and overlays.

use std::collections::BTreeMap;

use super::parts::Runs;
use crate::cache::{CacheForce, OtherPlan};
use crate::duration::DurationSeconds;
use crate::env_overlay::EnvOverlay;
use crate::names::OverlayName;
use crate::plan_request::PlanRequest;
use crate::select_settings::{SelectRun, SelectSettings, UncacheableRule};
use crate::shard_plan::ShardPlan;
use crate::task::{ListingStatus, TaskKey, TurboTask};
use crate::task_tag::TaskTag;
use crate::weight_rules::WeightRules;

impl PlanRequest {
    /// The request with one selection rule, no force, sampling or deferral.
    pub(in super::super) fn with_selection(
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

    /// The request with every task listed and every planned task kept.
    pub(in super::super) fn keeping_every_task(&self) -> Self {
        let listed = |_: &TaskKey, task| TurboTask {
            listing: ListingStatus::Listed,
            ..task
        };
        Self {
            tasks: self.tasks.clone().map_tasks(listed),
            ..self.with_selection(SelectRun::All, UncacheableRule::Always)
        }
    }

    /// A copy that defers to a run with the plan's tasks that `picks` choose.
    pub(in super::super) fn with_deferral(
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

    /// The request without `defer-to`.
    pub(in super::super) fn without_defer(&self) -> Self {
        Self {
            defer_to: None,
            ..self.clone()
        }
    }

    /// The request with default weights at `seconds`, no recordings or max.
    pub(in super::super) fn weigh_all_at(
        &self,
        seconds: DurationSeconds,
    ) -> Self {
        let weights = WeightRules {
            fallback: Vec::new(),
            default_seconds: seconds,
        };
        Self {
            weights,
            durations: BTreeMap::new(),
            max: None,
            ..self.clone()
        }
    }

    /// The request with a task of one `env:` tag, and no overlay by that name.
    pub(in super::super) fn tagged_env(&self, overlay: &OverlayName) -> Self {
        let tags = vec![TaskTag::Env(overlay.clone())];
        let tagged = |_: &TaskKey, task| TurboTask {
            tags: tags.clone(),
            package_tags: Vec::new(),
            pass_through_env: Vec::new(),
            ..task
        };
        let mut request = Self {
            tasks: self.tasks.clone().map_tasks(tagged),
            ..self.clone()
        };
        request.overlays.remove(overlay);
        request
    }

    /// The request with an overlay of this name.
    pub(in super::super) fn with_overlay(
        &self,
        name: &OverlayName,
        overlay: EnvOverlay,
    ) -> Self {
        let mut request = self.clone();
        request.overlays.insert(name.clone(), overlay);
        request
    }
}
