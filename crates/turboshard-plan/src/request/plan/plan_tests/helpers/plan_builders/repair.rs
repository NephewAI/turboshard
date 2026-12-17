//! Repairs a generated request so that every name it uses is defined.

use std::collections::BTreeSet;
use std::time::Duration;

use crate::names::{
    CapName, OverlayName, PoolName, TemplateVariable, VarValue,
};
use crate::request::overlay::EnvOverlay;
use crate::request::plan::PlanRequest;
use crate::runners::capabilities::CapabilityKind;
use crate::runners::pool::{RunnerPool, RunsOn};
use crate::shards::template::{ShardTemplate, TemplateVar};
use crate::tasks::tag::TaskTag;

impl PlanRequest {
    /// Returns the request with every name that its tags and templates use
    /// defined.
    pub(crate) fn into_repaired(self) -> Self {
        let tags: Vec<TaskTag> = self
            .tasks
            .iter()
            .flat_map(|(_, task)| task.all_tags().cloned())
            .collect();
        let template_needs: Vec<TaskTag> = list_named_variables(&self)
            .filter_map(|var| match var {
                TemplateVar::Needs(name) | TemplateVar::Has(name) => {
                    Some(TaskTag::Needs(name.clone()))
                }
                _ => None,
            })
            .collect();
        tags.iter()
            .chain(&template_needs)
            .fold(self, Self::with_tag_defined)
            .with_overlay_variables_passed_through()
            .with_variables_defined()
    }

    /// Defines a capability, where `a` is a host and any other name is a setup.
    fn define_capability(&mut self, name: &CapName) {
        let kind = if name.0 == "a" {
            CapabilityKind::Host
        } else {
            CapabilityKind::Setup(Duration::from_secs(5))
        };
        self.capabilities
            .defined
            .entry(name.clone())
            .or_insert(kind);
    }

    /// Defines the name that a tag uses.
    fn with_tag_defined(mut self, tag: &TaskTag) -> Self {
        match tag {
            TaskTag::Needs(name) | TaskTag::Before(name) => {
                self.define_capability(name);
            }
            TaskTag::Pool(name) => self.define_pool(name),
            TaskTag::Env(name) => {
                self.overlays.entry(name.clone()).or_default();
            }
            TaskTag::Other(_) => {}
        }
        self
    }

    /// Adds a pool of this name as a copy of the first pool.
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

    /// Lets every task pass through the variables that its overlays set.
    fn with_overlay_variables_passed_through(self) -> Self {
        let overlays = self.overlays.clone();
        let tasks = self.tasks.clone().map_tasks(|id, mut task| {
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
            task
        });
        Self { tasks, ..self }
    }

    /// Gives every user variable that a template names a value.
    fn with_variables_defined(self) -> Self {
        let named: BTreeSet<TemplateVariable> = list_named_variables(&self)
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

/// Lists every variable that a request's templates name.
fn list_named_variables(
    request: &PlanRequest,
) -> impl Iterator<Item = &TemplateVar> {
    let overlays = request.overlays.values();
    let from_overlays = overlays.flat_map(|overlay: &EnvOverlay| {
        overlay.when.iter().chain(overlay.set.values())
    });
    let labels = request.pools.iter().filter_map(|pool| match &pool.runs_on {
        RunsOn::Label(template) => Some(template),
        _ => None,
    });
    request
        .env
        .values()
        .chain(from_overlays)
        .chain(labels)
        .flat_map(ShardTemplate::named_variables)
}
