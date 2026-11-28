//! The matrix entry of a draft.

use std::collections::{BTreeMap, BTreeSet};

use indexmap::IndexMap;

use super::draft::{ShardDraft, ShardPosition};
use super::env::EnvRenderer;
use super::members::DraftMembers;
use super::render::ShardRenderer;
use crate::context::{ShardIndex, TemplateContext};
use crate::error::PlanError;
use crate::matrix::{CapFlag, MatrixEntry, MatrixTask};
use crate::names::{CapName, JobGroup};
use crate::pool::{RenderedRunsOn, RunnerPool, RunsOn};
use crate::task::TaskKey;
use crate::time::{DurationMillis, DurationSeconds};

/// A shard's tasks, shortest first, and their total seconds.
type ListedTasks = (IndexMap<TaskKey, MatrixTask>, DurationSeconds);

impl ShardRenderer<'_, '_> {
    /// The matrix entry of a draft.
    pub(super) fn matrix_entry(
        &self,
        group: &JobGroup,
        position: ShardPosition,
        draft: &ShardDraft<'_>,
        members: &DraftMembers<'_>,
    ) -> Result<MatrixEntry, PlanError> {
        let request = self.prepared.request;
        let pool = draft.pool;
        let ctx = self.template_context(group, position, pool);
        let env = EnvRenderer {
            overlays: &request.overlays,
            ctx: &ctx,
        };
        let (tasks, seconds) =
            self.list_tasks(&members.run_positions(), &env)?;
        Ok(MatrixEntry {
            name: position.shard_name(group, pool),
            group: group.clone(),
            index: ctx.index,
            pool: pool.name.clone(),
            runs_on: Self::runs_on(pool, &ctx)?,
            cpus: pool.shard.cpus,
            ram: pool.shard.runner_ram(),
            concurrency: pool.shard.concurrency,
            workers: pool.shard.task_workers(),
            seconds,
            needs: self.setup_flags(&members.setup_caps()),
            has: pool.has.iter().map(|c| (c.clone(), CapFlag::On)).collect(),
            env: env.render_all(request.env.iter())?,
            tasks,
        })
    }

    /// What a template can name for this shard.
    fn template_context<'c>(
        &'c self,
        group: &'c JobGroup,
        position: ShardPosition,
        pool: &'c RunnerPool,
    ) -> TemplateContext<'c> {
        let request = self.prepared.request;
        TemplateContext {
            run: &request.run,
            vars: &request.vars,
            group,
            pool: &pool.name,
            index: ShardIndex(position.index),
            profile: &pool.shard,
        }
    }

    /// A flag for every setup capability: whether the shard needs it.
    fn setup_flags(
        &self,
        setup: &BTreeSet<CapName>,
    ) -> BTreeMap<CapName, CapFlag> {
        let setups = self.prepared.request.capabilities.setup_capabilities();
        setups
            .map(|(name, _)| {
                (name.clone(), CapFlag::from(setup.contains(name)))
            })
            .collect()
    }

    /// The pool's `runs-on`, with a label template filled in.
    fn runs_on(
        pool: &RunnerPool,
        ctx: &TemplateContext<'_>,
    ) -> Result<RenderedRunsOn, PlanError> {
        Ok(match &pool.runs_on {
            RunsOn::Label(template) => {
                RenderedRunsOn::Label(template.render_shard(ctx)?)
            }
            RunsOn::Labels(labels) => RenderedRunsOn::Labels(labels.clone()),
            RunsOn::Group { group, labels } => RenderedRunsOn::Group {
                group: group.clone(),
                labels: labels.clone(),
            },
        })
    }

    /// The shard's tasks, shortest first, and their total seconds.
    fn list_tasks(
        &self,
        runs: &BTreeSet<usize>,
        env: &EnvRenderer<'_, '_>,
    ) -> Result<ListedTasks, PlanError> {
        let nodes = runs.iter().filter_map(|i| self.prepared.graph.node_at(*i));
        let mut nodes: Vec<_> = nodes.collect();
        nodes.sort_by(|a, b| {
            a.weight
                .duration
                .cmp(&b.weight.duration)
                .then_with(|| a.id.cmp(b.id))
        });
        let total: DurationMillis =
            nodes.iter().map(|node| node.weight.duration).sum();
        let tasks = nodes.into_iter().map(|node| {
            let task = MatrixTask {
                seconds: DurationSeconds::from(node.weight.duration),
                hash: node.task.hash.clone(),
                env: env.render_overlaid(node.id, node.task)?,
            };
            Ok((node.id.clone(), task))
        });
        Ok((
            tasks.collect::<Result<_, PlanError>>()?,
            DurationSeconds::from(total),
        ))
    }
}
