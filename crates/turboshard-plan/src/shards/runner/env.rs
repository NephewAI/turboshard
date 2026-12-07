//! The rendering of a shard's environment templates and task overlays.

use std::collections::BTreeMap;

use super::ShardRenderer;
use crate::error::PlanError;
use crate::names::{EnvVar, Rendered};
use crate::request::overlay::EnvOverlay;
use crate::shards::context::TemplateContext;
use crate::shards::template::ShardTemplate;
use crate::tasks::input::{TaskKey, TurboTask};
use crate::tasks::tag::TaskTag;

/// Environment variables with their rendered values.
pub(super) type RenderedEnv = BTreeMap<EnvVar, Rendered>;

impl ShardRenderer<'_, '_> {
    /// Renders named templates against the shard's context.
    pub(super) fn render_templates<'t>(
        templates: impl Iterator<Item = (&'t EnvVar, &'t ShardTemplate)>,
        ctx: &TemplateContext<'_>,
    ) -> Result<RenderedEnv, PlanError> {
        templates
            .map(|(name, template)| {
                Ok((name.clone(), template.render_shard(ctx)?))
            })
            .collect()
    }

    /// Renders the environment that the task's `env:` overlays set for this
    /// shard.
    pub(super) fn render_overlaid(
        &self,
        id: &TaskKey,
        task: &TurboTask,
        ctx: &TemplateContext<'_>,
    ) -> Result<RenderedEnv, PlanError> {
        let overlays = &self.prepared.request.overlays;
        let named = task.all_tags().filter_map(|tag| match tag {
            TaskTag::Env(name) => overlays.get(name),
            _ => None,
        });
        named
            .filter(|overlay| !overlay.except.contains(id))
            .map(|overlay| {
                if Self::can_apply_overlay(overlay, ctx)? {
                    Self::render_templates(overlay.set.iter(), ctx)
                } else {
                    Ok(RenderedEnv::new())
                }
            })
            .try_fold(RenderedEnv::new(), |mut env, set| {
                env.extend(set?);
                Ok(env)
            })
    }

    /// Returns whether the overlay's `when` template lets it apply to this
    /// shard.
    fn can_apply_overlay(
        overlay: &EnvOverlay,
        ctx: &TemplateContext<'_>,
    ) -> Result<bool, PlanError> {
        let when = overlay.when.as_ref();
        when.map_or(Ok(true), |when| Ok(when.render_shard(ctx)?.is_truthy()))
    }
}
