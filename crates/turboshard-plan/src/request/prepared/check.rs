//! Validation of the tags in a request against the config's capabilities, pools
//! and overlays.

mod before;
mod variable;

use super::PreparedRequest;
use crate::error::PlanError;
use crate::names::OverlayName;
use crate::tasks::input::{TaskKey, TurboTask};
use crate::tasks::tag::TaskTag;

impl PreparedRequest<'_> {
    /// Fails on the first tag that names a capability, pool or overlay that
    /// does not exist.
    pub(super) fn check_tags(&self) -> Result<(), PlanError> {
        let tasks = self.tasks.iter().enumerate();
        tasks
            .flat_map(|(at, (id, task))| {
                task.all_tags().map(move |tag| ((at, id, task), tag))
            })
            .try_for_each(|(task, tag)| self.check_tag(task, tag))
    }

    /// Fails when one tag names something that the config does not have, or
    /// when a `before:` tag makes its task wait for itself.
    fn check_tag(
        &self,
        (at, id, own): (usize, &TaskKey, &TurboTask),
        tag: &TaskTag,
    ) -> Result<(), PlanError> {
        let task = id.clone();
        match tag {
            TaskTag::Before(name) => self.check_before_tag(at, id, name),
            TaskTag::Needs(name)
                if self
                    .request
                    .capabilities
                    .capability_kind(name)
                    .is_none() =>
            {
                let known = self.request.capabilities.capability_names();
                Err(PlanError::UnknownCapability {
                    name: name.clone(),
                    task,
                    known,
                })
            }
            TaskTag::Pool(name) if self.request.pool_index(name).is_none() => {
                let pools = self.request.pools.iter();
                let pools = pools.map(|pool| pool.name.clone()).collect();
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

    /// Fails when an overlay does not exist or sets a variable that the task
    /// does not pass through.
    fn check_overlay(
        &self,
        id: &TaskKey,
        task: &TurboTask,
        name: &OverlayName,
    ) -> Result<(), PlanError> {
        let overlay = self.request.overlays.get(name).ok_or_else(|| {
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
