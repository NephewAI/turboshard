//! Checks of a request's tags and templates.

use super::PreparedRequest;
use crate::error::{CommaList, PlanError};
use crate::graph::GraphNode;
use crate::names::{InputText, OverlayName};
use crate::pool::RunsOn;
use crate::tag::TaskTag;
use crate::task::{TaskKey, TurboTask};
use crate::template::{ShardTemplate, TemplateError, TemplateVar};

/// Checks the names a prepared request uses against what the config has.
pub(super) struct PreparedCheck<'p, 'a> {
    /// The request and its graph.
    pub(super) prepared: &'p PreparedRequest<'a>,
}

impl PreparedCheck<'_, '_> {
    /// Fails on a dependency the graph lacks.
    pub(super) fn check_dependencies(&self) -> Result<(), PlanError> {
        let tasks = &self.prepared.request.tasks;
        let unknown = self.prepared.graph.nodes.iter().find_map(|node| {
            let deps = &node.task.deps;
            let dependency =
                deps.iter().find(|dep| !tasks.contains_key(*dep))?;
            Some(PlanError::UnknownDependency {
                task: node.id.clone(),
                dependency: dependency.clone(),
            })
        });
        unknown.map_or(Ok(()), Err)
    }

    /// Fails on a tag that names no capability, pool or overlay.
    pub(super) fn check_tags(&self) -> Result<(), PlanError> {
        let nodes = self.prepared.graph.nodes.iter();
        nodes
            .flat_map(|node| node.task.all_tags().map(move |tag| (node, tag)))
            .try_for_each(|(node, tag)| self.check_tag(node, tag))
    }

    /// Fails when one tag names nothing the config has.
    fn check_tag(
        &self,
        node: &GraphNode<'_>,
        tag: &TaskTag,
    ) -> Result<(), PlanError> {
        let prepared = self.prepared;
        let task = node.id.clone();
        match tag {
            TaskTag::Needs(name) if prepared.cap_index(name).is_none() => {
                let known = CommaList(prepared.names.clone());
                Err(PlanError::UnknownCapability {
                    name: name.clone(),
                    task,
                    known,
                })
            }
            TaskTag::Pool(name) if prepared.pool_index(name).is_none() => {
                let pools = prepared.request.pools.iter();
                let pools =
                    CommaList(pools.map(|pool| pool.name.clone()).collect());
                Err(PlanError::UnknownPool {
                    name: name.clone(),
                    task,
                    pools,
                })
            }
            TaskTag::Env(name) => self.check_overlay(node.id, node.task, name),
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

    /// Every template the config holds: env, overlays and pool labels.
    fn all_templates(&self) -> impl Iterator<Item = &ShardTemplate> {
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
    pub(super) fn check_variables(&self) -> Result<(), PlanError> {
        let vars = &self.prepared.request.vars;
        let missing = self.all_templates().find_map(|template| {
            let named = template.named_variables().find_map(|var| match var {
                TemplateVar::User(name) if !vars.contains_key(name) => {
                    Some(name)
                }
                _ => None,
            });
            Some((template, named?))
        });
        missing.map_or(Ok(()), |(template, name)| {
            let template = InputText(template.to_string());
            let name = name.clone();
            Err(TemplateError::Unknown { template, name }.into())
        })
    }
}
