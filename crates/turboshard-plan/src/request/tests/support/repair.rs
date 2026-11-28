//! Repairing a generated request so that every name it uses is defined.

use std::collections::BTreeSet;

use crate::capability::CapabilityKind;
use crate::names::{OverlayName, PoolName, TemplateVariable, VarValue};
use crate::overlay::EnvOverlay;
use crate::pool::{RunnerPool, RunsOn};
use crate::request::PlanRequest;
use crate::tag::TaskTag;
use crate::task::TaskKey;
use crate::template::{ShardTemplate, TemplateVar};
use crate::time::DurationSeconds;

impl PlanRequest {
    /// The request with every name its tags and templates use defined.
    pub(in super::super) fn into_repaired(self) -> Self {
        let tags: Vec<TaskTag> = self
            .tasks
            .values()
            .flat_map(|task| task.all_tags().cloned())
            .collect();
        tags.iter()
            .fold(self, Self::with_tag_defined)
            .without_unknown_dependencies()
            .with_overlay_variables_passed_through()
            .with_variables_defined()
    }

    /// Defines the name a tag uses.
    fn with_tag_defined(mut self, tag: &TaskTag) -> Self {
        match tag {
            TaskTag::Needs(name) => {
                let kind = if name.0 == "a" {
                    CapabilityKind::Host
                } else {
                    CapabilityKind::Setup(DurationSeconds(5))
                };
                self.capabilities
                    .defined
                    .entry(name.clone())
                    .or_insert(kind);
            }
            TaskTag::Pool(name) => self.define_pool(name),
            TaskTag::Env(name) => {
                self.overlays.entry(name.clone()).or_default();
            }
            TaskTag::Other(_) => {}
        }
        self
    }

    /// Drops dependencies on tasks the request lacks.
    fn without_unknown_dependencies(mut self) -> Self {
        let known: BTreeSet<TaskKey> = self.tasks.keys().cloned().collect();
        self.tasks.values_mut().for_each(|task| {
            task.deps.retain(|dep| known.contains(dep));
        });
        self
    }

    /// Adds a pool of this name, a copy of the first.
    fn define_pool(&mut self, name: &PoolName) {
        let missing = self.pools.iter().all(|pool| pool.name != *name);
        let first = self.pools.first().cloned().filter(|_| missing);
        if let Some(first) = first {
            self.pools.push(RunnerPool {
                name: name.clone(),
                ..first
            });
        }
    }

    /// Lets every task pass through what its overlays set.
    fn with_overlay_variables_passed_through(mut self) -> Self {
        let overlays = self.overlays.clone();
        self.tasks.iter_mut().for_each(|(id, task)| {
            let names: Vec<OverlayName> = task
                .all_tags()
                .filter_map(|tag| match tag {
                    TaskTag::Env(name) => Some(name.clone()),
                    _ => None,
                })
                .collect();
            let applying = names.iter().filter_map(|name| overlays.get(name));
            let applying =
                applying.filter(|overlay| !overlay.except.contains(id));
            task.pass_through_env.extend(
                applying.flat_map(|overlay| overlay.set.keys().cloned()),
            );
        });
        self
    }

    /// Gives every user variable a template names a value.
    fn with_variables_defined(self) -> Self {
        let overlays = self.overlays.values();
        let from_overlays = overlays.flat_map(|overlay: &EnvOverlay| {
            overlay.when.iter().chain(overlay.set.values())
        });
        let labels = self.pools.iter().filter_map(|pool| match &pool.runs_on {
            RunsOn::Label(template) => Some(template),
            _ => None,
        });
        let named: BTreeSet<TemplateVariable> = self
            .env
            .values()
            .chain(from_overlays)
            .chain(labels)
            .flat_map(ShardTemplate::named_variables)
            .filter_map(|var| match var {
                TemplateVar::User(name) => Some(name.clone()),
                _ => None,
            })
            .collect();
        let vars = named.into_iter().fold(self.vars, |mut vars, name| {
            vars.entry(name).or_insert(VarValue::from("x"));
            vars
        });
        Self { vars, ..self }
    }
}
