//! Repairing a generated request so that every name it uses is defined.

use std::collections::BTreeSet;

use crate::capability::CapabilityKind;
use crate::names::{OverlayName, PoolName, TemplateVariable, VarValue};
use crate::overlay::Overlay;
use crate::pool::{Pool, RunsOn};
use crate::request::PlanRequest;
use crate::tag::Tag;
use crate::task::TaskKey;
use crate::template::{Template, Var};
use crate::time::Seconds;

impl PlanRequest {
    /// The request with every name its tags and templates use defined.
    pub(in super::super) fn repaired(mut self) -> Self {
        let tags: Vec<Tag> = self
            .tasks
            .values()
            .flat_map(|task| task.all_tags().cloned())
            .collect();
        for tag in &tags {
            match tag {
                Tag::Needs(name) => {
                    let kind = if name.0 == "a" {
                        CapabilityKind::Host
                    } else {
                        CapabilityKind::Setup(Seconds(5))
                    };
                    self.capabilities
                        .defined
                        .entry(name.clone())
                        .or_insert(kind);
                }
                Tag::Pool(name) => self.define_pool(name),
                Tag::Env(name) => {
                    self.overlays.entry(name.clone()).or_default();
                }
                Tag::Other(_) => {}
            }
        }
        self.drop_unknown_dependencies();
        self.pass_overlay_variables_through();
        self.define_variables();
        self
    }

    /// Drops dependencies on tasks the request lacks.
    fn drop_unknown_dependencies(&mut self) {
        let known: BTreeSet<TaskKey> = self.tasks.keys().cloned().collect();
        for task in self.tasks.values_mut() {
            task.deps.retain(|dep| known.contains(dep));
        }
    }

    /// Adds a pool of this name, a copy of the first.
    fn define_pool(&mut self, name: &PoolName) {
        let missing = self.pools.iter().all(|pool| pool.name != *name);
        let first = self.pools.first().cloned().filter(|_| missing);
        if let Some(first) = first {
            self.pools.push(Pool {
                name: name.clone(),
                ..first
            });
        }
    }

    /// Lets every task pass through what its overlays set.
    fn pass_overlay_variables_through(&mut self) {
        let overlays = self.overlays.clone();
        for (id, task) in &mut self.tasks {
            let names: Vec<OverlayName> = task
                .all_tags()
                .filter_map(|tag| match tag {
                    Tag::Env(name) => Some(name.clone()),
                    _ => None,
                })
                .collect();
            for overlay in names.iter().filter_map(|name| overlays.get(name)) {
                if !overlay.except.contains(id) {
                    task.pass_through_env.extend(overlay.set.keys().cloned());
                }
            }
        }
    }

    /// Gives every user variable a template names a value.
    fn define_variables(&mut self) {
        let overlays = self.overlays.values();
        let from_overlays = overlays.flat_map(|overlay: &Overlay| {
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
            .flat_map(Template::variables)
            .filter_map(|var| match var {
                Var::User(name) => Some(name.clone()),
                _ => None,
            })
            .collect();
        for name in named {
            self.vars.entry(name).or_insert(VarValue::from("x"));
        }
    }
}
