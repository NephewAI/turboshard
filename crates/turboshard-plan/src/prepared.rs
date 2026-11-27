//! A request checked and indexed, ready for the planner's steps.

use std::collections::BTreeSet;

use crate::capability::CapabilityKind;
use crate::error::{List, PlanError};
use crate::graph::{Graph, Node};
use crate::names::{CapName, InputText, JobGroup, OverlayName, PoolName};
use crate::pool::RunsOn;
use crate::request::PlanRequest;
use crate::tag::Tag;
use crate::task::{Task, TaskKey};
use crate::template::{Template, TemplateError, Var};

/// Hosts and setups among a set of needs.
pub(crate) type Split = (BTreeSet<CapName>, BTreeSet<CapName>);

/// A request with its graph built and its names resolved.
pub(crate) struct Prepared<'a> {
    /// The request.
    pub(crate) request: &'a PlanRequest,
    /// The task graph.
    pub(crate) graph: Graph<'a>,
    /// Every capability name, sorted: its index is its position.
    pub(crate) names: Vec<CapName>,
}

impl<'a> Prepared<'a> {
    /// Builds the graph and checks every tag and template.
    pub(crate) fn new(request: &'a PlanRequest) -> Result<Self, PlanError> {
        let graph = Graph::build(request);
        let names = request.capabilities.names();
        let prepared = Self {
            request,
            graph,
            names,
        };
        prepared.check_tags()?;
        prepared.check_templates()?;
        Ok(prepared)
    }

    /// The index of a capability name.
    pub(crate) fn cap_index(&self, name: &CapName) -> Option<usize> {
        self.names.binary_search(name).ok()
    }

    /// The index of a pool name.
    pub(crate) fn pool_index(&self, name: &PoolName) -> Option<usize> {
        self.request
            .pools
            .iter()
            .position(|pool| pool.name == *name)
    }

    /// Whether a capability is a host.
    pub(crate) fn is_host(&self, name: &CapName) -> bool {
        self.request.capabilities.kind(name) == Some(CapabilityKind::Host)
    }

    /// The job groups of the profile's pools, in order of first appearance.
    pub(crate) fn groups(&self) -> Vec<JobGroup> {
        let mut groups: Vec<JobGroup> = Vec::new();
        for pool in &self.request.pools {
            if !groups.contains(&pool.group) {
                groups.push(pool.group.clone());
            }
        }
        groups
    }

    /// The setup capabilities among a set of needs, and the hosts.
    pub(crate) fn split(&self, needs: &BTreeSet<CapName>) -> Split {
        needs.iter().cloned().partition(|name| self.is_host(name))
    }

    /// Fails on a tag that names no capability, pool or overlay.
    fn check_tags(&self) -> Result<(), PlanError> {
        for node in &self.graph.nodes {
            for tag in node.task.all_tags() {
                self.check_tag(node, tag)?;
            }
        }
        Ok(())
    }

    /// Fails when one tag names nothing the config has.
    fn check_tag(&self, node: &Node<'_>, tag: &Tag) -> Result<(), PlanError> {
        let task = node.id.clone();
        match tag {
            Tag::Needs(name) if self.cap_index(name).is_none() => {
                let known = List(self.names.clone());
                Err(PlanError::UnknownCapability {
                    name: name.clone(),
                    task,
                    known,
                })
            }
            Tag::Pool(name) if self.pool_index(name).is_none() => {
                let pools =
                    self.request.pools.iter().map(|pool| pool.name.clone());
                let pools = List(pools.collect());
                Err(PlanError::UnknownPool {
                    name: name.clone(),
                    task,
                    pools,
                })
            }
            Tag::Env(name) => self.check_overlay(node.id, node.task, name),
            Tag::Needs(_) | Tag::Pool(_) | Tag::Other(_) => Ok(()),
        }
    }

    /// Fails when an overlay is missing, or sets what the task keeps out.
    fn check_overlay(
        &self,
        id: &TaskKey,
        task: &Task,
        name: &OverlayName,
    ) -> Result<(), PlanError> {
        let Some(overlay) = self.request.overlays.get(name) else {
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
        let overlays = self.request.overlays.values();
        let overlays =
            overlays.flat_map(|o| o.when.iter().chain(o.set.values()));
        let labels =
            self.request
                .pools
                .iter()
                .filter_map(|pool| match &pool.runs_on {
                    RunsOn::Label(template) => Some(template),
                    RunsOn::Labels(_) | RunsOn::Group { .. } => None,
                });
        self.request.env.values().chain(overlays).chain(labels)
    }

    /// Fails when a template names a variable the `vars` input lacks.
    fn check_templates(&self) -> Result<(), PlanError> {
        let missing = self.templates().find_map(|template| {
            let vars = template.variables();
            let named = vars.into_iter().find_map(|var| match var {
                Var::User(name) if !self.request.vars.contains_key(name) => {
                    Some(name)
                }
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
