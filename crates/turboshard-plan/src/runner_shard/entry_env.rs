//! The environment templates of one shard entry, rendered.

use std::collections::BTreeMap;

use super::ShardRenderer;
use crate::env_overlay::EnvOverlay;
use crate::names::{EnvVar, Rendered};
use crate::plan_error::PlanError;
use crate::shard_template::{OverlayCondition, ShardTemplate};
use crate::task::{TaskKey, TurboTask};
use crate::task_tag::TaskTag;
use crate::template_context::TemplateContext;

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

    /// The environment the task's `env:` overlays set, for this shard.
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
                if Self::can_apply_overlay(overlay, ctx)?
                    == OverlayCondition::Applies
                {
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

    /// Whether the overlay's `when` lets it apply to this shard.
    fn can_apply_overlay(
        overlay: &EnvOverlay,
        ctx: &TemplateContext<'_>,
    ) -> Result<OverlayCondition, PlanError> {
        let when = overlay.when.as_ref();
        when.map_or(Ok(OverlayCondition::Applies), |when| {
            Ok(OverlayCondition::from(&when.render_shard(ctx)?))
        })
    }
}
