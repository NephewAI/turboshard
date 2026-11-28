//! Variations on a request: other selection, deferral, weights and overlays.

use std::collections::BTreeMap;

use super::parts::Runs;
use crate::cache::{CacheForce, OtherPlan, TaskSample};
use crate::names::OverlayName;
use crate::overlay::EnvOverlay;
use crate::plan::ShardPlan;
use crate::request::PlanRequest;
use crate::selection::{SelectRun, SelectSettings, UncacheableRule};
use crate::tag::TaskTag;
use crate::task::{ListingStatus, TaskKey, TurboTask};
use crate::time::DurationSeconds;
use crate::weights::WeightRules;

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
            sample: TaskSample::All,
            defer_to,
            ..self.clone()
        }
    }

    /// The request with every task listed and every planned task kept.
    pub(in super::super) fn keeping_every_task(&self) -> Self {
        let tasks = self.tasks.iter().map(|(id, task)| {
            let listing = ListingStatus::Listed;
            (
                id.clone(),
                TurboTask {
                    listing,
                    ..task.clone()
                },
            )
        });
        Self {
            tasks: tasks.collect(),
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
    pub(in super::super) fn tagged_env(
        &self,
        id: &TaskKey,
        task: &TurboTask,
        overlay: &OverlayName,
    ) -> Self {
        let tags = vec![TaskTag::Env(overlay.clone())];
        let task = TurboTask {
            tags,
            package_tags: Vec::new(),
            pass_through_env: Vec::new(),
            deps: Vec::new(),
            ..task.clone()
        };
        let mut request = self.clone();
        request.tasks.insert(id.clone(), task);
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
