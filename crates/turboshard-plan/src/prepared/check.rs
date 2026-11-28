//! Checks of a request's tags and templates.

use super::Prepared;
use crate::error::{List, PlanError};
use crate::graph::Node;
use crate::names::{InputText, OverlayName};
use crate::pool::RunsOn;
use crate::tag::Tag;
use crate::task::{Task, TaskKey};
use crate::template::{Template, TemplateError, Var};

/// Checks the names a prepared request uses against what the config has.
pub(super) struct Check<'p, 'a> {
    /// The request and its graph.
    pub(super) prepared: &'p Prepared<'a>,
}

impl Check<'_, '_> {
    /// Fails on a dependency the graph lacks.
    pub(super) fn dependencies(&self) -> Result<(), PlanError> {
        let tasks = &self.prepared.request.tasks;
        for node in &self.prepared.graph.nodes {
            let missing =
                node.task.deps.iter().find(|dep| !tasks.contains_key(*dep));
            if let Some(dependency) = missing {
                return Err(PlanError::UnknownDependency {
                    task: node.id.clone(),
                    dependency: dependency.clone(),
                });
            }
        }
        Ok(())
    }

    /// Fails on a tag that names no capability, pool or overlay.
    pub(super) fn tags(&self) -> Result<(), PlanError> {
        for node in &self.prepared.graph.nodes {
            for tag in node.task.all_tags() {
                self.tag(node, tag)?;
            }
        }
        Ok(())
    }

    /// Fails when one tag names nothing the config has.
    fn tag(&self, node: &Node<'_>, tag: &Tag) -> Result<(), PlanError> {
        let prepared = self.prepared;
        let task = node.id.clone();
        match tag {
            Tag::Needs(name) if prepared.cap_index(name).is_none() => {
                let known = List(prepared.names.clone());
                Err(PlanError::UnknownCapability {
                    name: name.clone(),
                    task,
                    known,
                })
            }
            Tag::Pool(name) if prepared.pool_index(name).is_none() => {
                let pools = prepared.request.pools.iter();
                let pools = List(pools.map(|pool| pool.name.clone()).collect());
                Err(PlanError::UnknownPool {
                    name: name.clone(),
                    task,
                    pools,
                })
            }
            Tag::Env(name) => self.overlay(node.id, node.task, name),
            Tag::Needs(_) | Tag::Pool(_) | Tag::Other(_) => Ok(()),
        }
    }

    /// Fails when an overlay is missing, or sets what the task keeps out.
    fn overlay(
        &self,
        id: &TaskKey,
        task: &Task,
        name: &OverlayName,
    ) -> Result<(), PlanError> {
        let Some(overlay) = self.prepared.request.overlays.get(name) else {
            return Err(PlanError::UnknownOverlay {
                name: name.clone(),
                task: id.clone(),
            });
        };
        let outside = overlay
            .set
            .keys()
            .find(|var| !task.pass_through_env.contains(var));
        match outside {
            Some(variable) if !overlay.except.contains(id) => {
                Err(PlanError::OverlayOutsidePassThrough {
                    overlay: name.clone(),
                    variable: variable.clone(),
                    task: id.clone(),
                })
            }
            _ => Ok(()),
        }
    }

    /// Every template the config holds: env, overlays and pool labels.
    fn templates(&self) -> impl Iterator<Item = &Template> {
        let request = self.prepared.request;
        let overlays = request.overlays.values();
        let overlays =
            overlays.flat_map(|o| o.when.iter().chain(o.set.values()));
        let labels =
            request.pools.iter().filter_map(|pool| match &pool.runs_on {
                RunsOn::Label(template) => Some(template),
                RunsOn::Labels(_) | RunsOn::Group { .. } => None,
            });
        request.env.values().chain(overlays).chain(labels)
    }

    /// Fails when a template names a variable the `vars` input lacks.
    pub(super) fn variables(&self) -> Result<(), PlanError> {
        let vars = &self.prepared.request.vars;
        let missing = self.templates().find_map(|template| {
            let named = template.variables().find_map(|var| match var {
                Var::User(name) if !vars.contains_key(name) => Some(name),
                _ => None,
            });
            Some((template, named?))
        });
        match missing {
            Some((template, name)) => {
                let template = InputText(template.to_string());
                Err(TemplateError::Unknown {
                    template,
                    name: name.clone(),
                }
                .into())
            }
            None => Ok(()),
        }
    }
}
