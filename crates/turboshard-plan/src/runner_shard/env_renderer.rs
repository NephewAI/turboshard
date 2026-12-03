//! The environment templates of one shard, rendered.

use std::collections::BTreeMap;

use crate::env_overlay::{EnvOverlay, OverlayMap};
use crate::names::{EnvVar, Rendered};
use crate::plan_error::PlanError;
use crate::shard_template::{OverlayCondition, ShardTemplate};
use crate::task::{TaskKey, TurboTask};
use crate::task_tag::TaskTag;
use crate::template_context::TemplateContext;

/// Environment variables with their rendered values.
pub(super) type RenderedEnv = BTreeMap<EnvVar, Rendered>;

/// Renders environment templates against one shard's context.
pub(super) struct EnvRenderer<'c, 'a> {
    /// The config's overlays.
    pub(super) overlays: &'c OverlayMap,
    /// What the templates can name.
    pub(super) ctx: &'c TemplateContext<'a>,
}

impl EnvRenderer<'_, '_> {
    /// Renders named templates.
    pub(super) fn render_all<'t>(
        &self,
        templates: impl Iterator<Item = (&'t EnvVar, &'t ShardTemplate)>,
    ) -> Result<RenderedEnv, PlanError> {
        templates
            .map(|(name, template)| {
                Ok((name.clone(), template.render_shard(self.ctx)?))
            })
            .collect()
    }

    /// The environment the task's `env:` overlays set, for this shard.
    pub(super) fn render_overlaid(
        &self,
        id: &TaskKey,
        task: &TurboTask,
    ) -> Result<RenderedEnv, PlanError> {
        let named = task.all_tags().filter_map(|tag| match tag {
            TaskTag::Env(name) => self.overlays.get(name),
            _ => None,
        });
        named
            .filter(|overlay| !overlay.except.contains(id))
            .map(|overlay| {
                if self.can_apply_overlay(overlay)? == OverlayCondition::Applies
                {
                    self.render_all(overlay.set.iter())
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
        &self,
        overlay: &EnvOverlay,
    ) -> Result<OverlayCondition, PlanError> {
        let when = overlay.when.as_ref();
        when.map_or(Ok(OverlayCondition::Applies), |when| {
            Ok(OverlayCondition::from(&when.render_shard(self.ctx)?))
        })
    }
}
