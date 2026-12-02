//! Checks of a request's tags and templates.

mod variable_check;

use super::PreparedRequest;
use crate::names::OverlayName;
use crate::plan_error::{CommaList, PlanError};
use crate::task::{TaskKey, TurboTask};
use crate::task_tag::TaskTag;

/// Checks the names a prepared request uses against what the config has.
pub(super) struct PreparedCheck<'p, 'a> {
    /// The request and its graph.
    pub(super) prepared: &'p PreparedRequest<'a>,
}

impl PreparedCheck<'_, '_> {
    /// Fails on a tag that names no capability, pool or overlay.
    pub(super) fn check_tags(&self) -> Result<(), PlanError> {
        let tasks = self.prepared.tasks.iter();
        tasks
            .flat_map(|(id, task)| {
                task.all_tags().map(move |tag| ((id, task), tag))
            })
            .try_for_each(|(task, tag)| self.check_tag(task, tag))
    }

    /// Fails when one tag names nothing the config has.
    fn check_tag(
        &self,
        (id, own): (&TaskKey, &TurboTask),
        tag: &TaskTag,
    ) -> Result<(), PlanError> {
        let (prepared, task) = (self.prepared, id.clone());
        match tag {
            TaskTag::Needs(name) if !prepared.knows_cap(name) => {
                let known =
                    CommaList(prepared.request.capabilities.capability_names());
                Err(PlanError::UnknownCapability {
                    name: name.clone(),
                    task,
                    known,
                })
            }
            TaskTag::Pool(name)
                if prepared.request.pool_index(name).is_none() =>
            {
                let pools = prepared.request.pools.iter();
                let pools =
                    CommaList(pools.map(|pool| pool.name.clone()).collect());
                Err(PlanError::UnknownPool {
                    name: name.clone(),
                    task,
                    pools,
                })
            }
            TaskTag::Env(name) => self.check_overlay(id, own, name),
            TaskTag::Needs(_) | TaskTag::Pool(_) | TaskTag::Other(_) => Ok(()),
        }
    }

    /// Fails when an overlay is missing, or sets what the task keeps out.
    fn check_overlay(
        &self,
        id: &TaskKey,
        task: &TurboTask,
        name: &OverlayName,
    ) -> Result<(), PlanError> {
        let overlay =
            self.prepared.request.overlays.get(name).ok_or_else(|| {
                PlanError::UnknownOverlay {
                    name: name.clone(),
                    task: id.clone(),
                }
            })?;
        let outside = overlay
            .set
            .keys()
            .find(|var| !task.pass_through_env.contains(var));
        outside.filter(|_| !overlay.except.contains(id)).map_or(
            Ok(()),
            |variable| {
                Err(PlanError::OverlayOutsidePassThrough {
                    overlay: name.clone(),
                    variable: variable.clone(),
                    task: id.clone(),
                })
            },
        )
    }
}
