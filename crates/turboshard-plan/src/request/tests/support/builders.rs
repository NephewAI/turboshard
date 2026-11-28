//! Variations on a request: other selection, deferral, weights and overlays.

use std::collections::BTreeMap;

use super::parts::Runs;
use crate::cache::{Force, OtherPlan, Sample};
use crate::names::OverlayName;
use crate::overlay::Overlay;
use crate::plan::Plan;
use crate::request::PlanRequest;
use crate::selection::{SelectRun, Selection, Uncacheable};
use crate::tag::Tag;
use crate::task::{Task, TaskKey};
use crate::time::Seconds;
use crate::weights::Weights;

impl PlanRequest {
    /// The request with one selection rule, no force, sampling or deferral.
    pub(in super::super) fn selecting(
        &self,
        run: SelectRun,
        rule: Uncacheable,
    ) -> Self {
        let selection = Selection {
            run,
            uncacheable: rule,
        };
        let defer_to = None;
        Self {
            selection,
            force: Force::Off,
            sample: Sample::All,
            defer_to,
            ..self.clone()
        }
    }

    /// A copy that defers to a run with the plan's tasks that `picks` choose.
    pub(in super::super) fn deferring(
        &self,
        before: &Plan,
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
    pub(in super::super) fn standalone(&self) -> Self {
        Self {
            defer_to: None,
            ..self.clone()
        }
    }

    /// The request with default weights at `seconds`, no recordings or max.
    pub(in super::super) fn weighed_at(&self, seconds: Seconds) -> Self {
        let weights = Weights {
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
        task: &Task,
        overlay: &OverlayName,
    ) -> Self {
        let tags = vec![Tag::Env(overlay.clone())];
        let task = Task {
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
        overlay: Overlay,
    ) -> Self {
        let mut request = self.clone();
        request.overlays.insert(name.clone(), overlay);
        request
    }
}
