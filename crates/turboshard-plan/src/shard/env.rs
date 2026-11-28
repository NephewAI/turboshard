//! The environment templates of one shard, rendered.

use std::collections::BTreeMap;

use crate::context::TemplateContext;
use crate::error::PlanError;
use crate::names::{EnvVar, Rendered};
use crate::overlay::{Overlay, Overlays};
use crate::tag::Tag;
use crate::task::{Task, TaskKey};
use crate::template::{Condition, Template};

/// Environment variables with their rendered values.
pub(super) type Env = BTreeMap<EnvVar, Rendered>;

/// Renders environment templates against one shard's context.
pub(super) struct EnvRenderer<'c, 'a> {
    /// The config's overlays.
    pub(super) overlays: &'c Overlays,
    /// What the templates can name.
    pub(super) ctx: &'c TemplateContext<'a>,
}

impl EnvRenderer<'_, '_> {
    /// Renders named templates.
    pub(super) fn all<'t>(
        &self,
        templates: impl Iterator<Item = (&'t EnvVar, &'t Template)>,
    ) -> Result<Env, PlanError> {
        templates
            .map(|(name, template)| {
                Ok((name.clone(), template.render(self.ctx)?))
            })
            .collect()
    }

    /// The environment the task's `env:` overlays set, for this shard.
    pub(super) fn overlaid(
        &self,
        id: &TaskKey,
        task: &Task,
    ) -> Result<Env, PlanError> {
        let named = task.all_tags().filter_map(|tag| match tag {
            Tag::Env(name) => self.overlays.get(name),
            _ => None,
        });
        named
            .filter(|overlay| !overlay.except.contains(id))
            .map(|overlay| {
                if self.applies(overlay)? == Condition::Applies {
                    self.all(overlay.set.iter())
                } else {
                    Ok(Env::new())
                }
            })
            .try_fold(Env::new(), |mut env, set| {
                env.extend(set?);
                Ok(env)
            })
    }

    /// Whether the overlay's `when` lets it apply to this shard.
    fn applies(&self, overlay: &Overlay) -> Result<Condition, PlanError> {
        let when = overlay.when.as_ref();
        when.map_or(Ok(Condition::Applies), |when| {
            Ok(when.render(self.ctx)?.condition())
        })
    }
}
